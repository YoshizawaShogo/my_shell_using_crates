//! X11 の `CLIPBOARD` セレクションをシェル自身が持つ (`copy` ビルトイン用)。
//!
//! X11 には「クリップボードへ書き込む」操作が無く、コピーしたクライアントがデータを
//! 持ち続け、別のクライアントが貼り付けるときに渡す。シェルは常駐するプロセスなので
//! 持ち主に向いており、外部コマンド (`xclip` / `xsel`) は要らない。
//!
//! Wayland は使わない。端末の中のプログラムは自分のサーフェスを持たないので、コア
//! プロトコルではセレクションを設定できず、それを許す `wlr-data-control` 系の拡張も
//! GNOME などは提供しない。Wayland のセッションでも XWayland が動いている (WSLg 含む)
//! ので、X11 で渡す。WSLg は X11 のクリップボードを Windows 側と同期する。
//!
//! コピーは 2 段に分かれる。セレクションの取得は呼び出し元のスレッドで 1 往復
//! ([`X11Clipboard::set`])、後から届く変換要求への応答は専用のスレッド ([`Shared::serve`])。
//! 実装は my_editor の src/clipboard/x11.rs と同じ。
//!
//! 応答用のスレッドは接続を使うだけで getenv / setenv を呼ばない (`DISPLAY` を読むのは
//! 接続を作る [`X11Clipboard::spawn`] で、呼び出し元のメインスレッド)。

use std::sync::{Arc, Mutex};

use x11rb::connection::{Connection, RequestConnection as _};
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ConnectionExt as _, CreateWindowAux, EventMask, PropMode,
    SELECTION_NOTIFY_EVENT, SelectionNotifyEvent, SelectionRequestEvent, Window, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

/// クリップボードの持ち主が名乗る必要のある atom。接続時に 1 度だけ intern する。
struct Atoms {
    clipboard: Atom,
    targets: Atom,
    utf8_string: Atom,
    text_plain_utf8: Atom,
}

impl Atoms {
    fn intern(connection: &RustConnection) -> Result<Self, String> {
        let atom = |name: &str| -> Result<Atom, String> {
            Ok(connection
                .intern_atom(false, name.as_bytes())
                .map_err(|error| error.to_string())?
                .reply()
                .map_err(|error| error.to_string())?
                .atom)
        };
        Ok(Self {
            clipboard: atom("CLIPBOARD")?,
            targets: atom("TARGETS")?,
            utf8_string: atom("UTF8_STRING")?,
            text_plain_utf8: atom("text/plain;charset=utf-8")?,
        })
    }
}

/// 2 段のどちらも使うもの: 接続、セレクションを持つウィンドウ、渡すテキスト。
struct Shared {
    connection: RustConnection,
    window: Window,
    atoms: Atoms,
    /// 貼り付けるクライアントに渡すテキスト。他のクライアントにクリップボードを
    /// 取られたら空にして、古いコピーを渡さないようにする。
    text: Mutex<Vec<u8>>,
}

pub struct X11Clipboard {
    shared: Arc<Shared>,
}

impl X11Clipboard {
    /// `DISPLAY` の X サーバーに接続し、貼り付けへの応答を始める。
    ///
    /// 接続先が無い (`DISPLAY` が未設定、または接続・ハンドシェイクに失敗) なら `None`。
    /// 応答用のスレッドが自分の参照を持つので、プロセスが生きている間はセレクションを
    /// 渡し続ける。
    pub fn spawn() -> Option<Self> {
        let (connection, screen_index) = x11rb::connect(None).ok()?;
        let root = connection.setup().roots.get(screen_index)?.root;
        let window = connection.generate_id().ok()?;
        // 表示はしない。セレクションを持ち、それに伴う要求を受け取るためだけのウィンドウ。
        connection
            .create_window(
                x11rb::COPY_DEPTH_FROM_PARENT,
                window,
                root,
                0,
                0,
                1,
                1,
                0,
                WindowClass::INPUT_OUTPUT,
                x11rb::COPY_FROM_PARENT,
                &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
            )
            .ok()?;
        let atoms = Atoms::intern(&connection).ok()?;
        connection.flush().ok()?;
        let shared = Arc::new(Shared {
            connection,
            window,
            atoms,
            text: Mutex::new(Vec::new()),
        });
        let server = Arc::clone(&shared);
        std::thread::Builder::new()
            .name("x11-clipboard".to_owned())
            .spawn(move || server.serve())
            .ok()?;
        Some(Self { shared })
    }

    /// クリップボードを取得し、以後 `text` を渡す。
    ///
    /// 取得できたかはサーバーに問い合わせて確かめる。拒否されたのに成功したように
    /// 見えると、貼り付けるまで失敗に気づけないため。
    pub fn set(&self, text: &str) -> Result<(), String> {
        let shared = &self.shared;
        // プロパティは 1 回の要求で渡すので、収まらないテキストはここで断る (INCR 転送は
        // 未実装)。貼り付けのときではなく、報告できるコピーのときに断る。
        let limit = shared.connection.maximum_request_bytes();
        if text.len() + CHANGE_PROPERTY_OVERHEAD > limit {
            return Err(format!(
                "the clipboard takes at most {}KiB",
                (limit - CHANGE_PROPERTY_OVERHEAD) / 1024
            ));
        }
        *shared.text.lock().map_err(|error| error.to_string())? = text.as_bytes().to_vec();
        shared
            .connection
            .set_selection_owner(shared.window, shared.atoms.clipboard, x11rb::CURRENT_TIME)
            .map_err(|error| error.to_string())?;
        shared
            .connection
            .flush()
            .map_err(|error| error.to_string())?;
        let owner = shared
            .connection
            .get_selection_owner(shared.atoms.clipboard)
            .map_err(|error| error.to_string())?
            .reply()
            .map_err(|error| error.to_string())?
            .owner;
        if owner != shared.window {
            return Err("could not take ownership of the clipboard".to_owned());
        }
        Ok(())
    }
}

/// ChangeProperty 要求の固定部分。テキストと同じ要求サイズの上限を分け合う。
const CHANGE_PROPERTY_OVERHEAD: usize = 24;

impl Shared {
    /// 接続が切れるまで変換要求に応える。切れたら渡すものが無いのでスレッドも終わる。
    fn serve(&self) {
        while let Ok(event) = self.connection.wait_for_event() {
            match event {
                Event::SelectionRequest(request) => {
                    // 応答の失敗は要求側の問題で (貼り付け中にウィンドウが消えるのは
                    // よくある)、報告する相手もいないので、次の要求に応え続ける。
                    let _ = self.answer(&request);
                }
                // 他のクライアントがクリップボードを持ったので、手元のものはもう
                // ユーザーが最後にコピーしたものではない。
                Event::SelectionClear(_) => {
                    if let Ok(mut text) = self.text.lock() {
                        text.clear();
                    }
                }
                _ => {}
            }
        }
    }

    fn answer(&self, request: &SelectionRequestEvent) -> Result<(), String> {
        let text = self.text.lock().map_err(|error| error.to_string())?.clone();
        // 古いクライアントは target の atom 自体にデータを求める。
        let property = if request.property == x11rb::NONE {
            request.target
        } else {
            request.property
        };
        let string: Atom = AtomEnum::STRING.into();
        let supplied = if request.target == self.atoms.targets {
            let targets = [
                self.atoms.targets,
                self.atoms.utf8_string,
                self.atoms.text_plain_utf8,
                string,
            ];
            self.connection
                .change_property32(
                    PropMode::REPLACE,
                    request.requestor,
                    property,
                    AtomEnum::ATOM,
                    &targets,
                )
                .map_err(|error| error.to_string())?;
            true
        } else if request.target == self.atoms.utf8_string
            || request.target == self.atoms.text_plain_utf8
            || request.target == string
        {
            self.connection
                .change_property8(
                    PropMode::REPLACE,
                    request.requestor,
                    property,
                    request.target,
                    &text,
                )
                .map_err(|error| error.to_string())?;
            true
        } else {
            false
        };
        // 渡せない target は property を None にして断る。
        let notify = SelectionNotifyEvent {
            response_type: SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: request.time,
            requestor: request.requestor,
            selection: request.selection,
            target: request.target,
            property: if supplied { property } else { x11rb::NONE },
        };
        self.connection
            .send_event(false, request.requestor, EventMask::NO_EVENT, notify)
            .map_err(|error| error.to_string())?;
        self.connection.flush().map_err(|error| error.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 本物の X サーバーにテキストを渡し、`xsel` で貼り付けて確かめる。セレクションの
    /// 受け渡しは 2 つのクライアントの間でしか起きないので、これ以外に確かめようがない。
    /// テストを走らせたマシンのクリップボードを書き換えるので既定では実行しない。
    /// `cargo test -- --ignored x11_clipboard` で実行する。
    #[test]
    #[ignore = "touches the machine's real clipboard and needs an X server plus xsel"]
    fn x11_clipboard_text_can_be_pasted_by_another_client() {
        let Some(clipboard) = X11Clipboard::spawn() else {
            panic!("no X server to talk to (DISPLAY unset or connection refused)");
        };
        let text = "コピー test 漢字\nsecond line";
        clipboard.set(text).expect("claiming the clipboard");

        let pasted = std::process::Command::new("xsel")
            .args(["--clipboard", "--output"])
            .output()
            .expect("running xsel");
        assert_eq!(String::from_utf8_lossy(&pasted.stdout), text);
    }
}
