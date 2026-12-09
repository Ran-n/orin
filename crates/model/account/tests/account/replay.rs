// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.658879
//+ Revised: 	2026/11/30 03:59:39.316016
// -----------------------------------------------------------------------------

//! Replaying the service's golden files: a server that answers with a file's answer, its
//! placeholders filled (a `png` answer is a picture with its `ETag`), and checks the request it got
//! against the file's: method, route, token, `If-Match`, `If-None-Match`, and its body or picture.

use orin_account::{
    AccountClient, Endpoint,
    testing::server::{Handler, Reply, Request, Server},
};
use orin_http::Https;
use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

/// What the placeholders stand for in a replayed answer.
pub const TOKEN: &str = "golden-token";
pub const CODE: &str = "ABCD-EFGH-JKLM-NPQR-STUV-WXYZ-2345-6789";

pub fn golden_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
}

pub fn golden(name: &str) -> Value {
    let text = fs::read_to_string(golden_folder().join(format!("{name}.json"))).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// The golden answer with each placeholder given a value of its shape.
pub fn filled(answer: &Value) -> Value {
    let text = answer
        .to_string()
        .replace("\"<token>\"", &format!("\"{TOKEN}\""))
        .replace("\"<recovery_code>\"", &format!("\"{CODE}\""))
        .replace("\"<timestamp>\"", "\"2026-11-29T10:00:00Z\"")
        .replace("\"<etag>\"", "\"\\\"7\\\"\"")
        .replace("\"<integer>\"", "7");
    serde_json::from_str(&text).unwrap()
}

/// A server that answers every request with the golden answer and keeps the request it got.
pub struct Replay {
    server: Server,
    seen: Arc<Mutex<Option<Request>>>,
}

impl Replay {
    pub fn of(file: &Value) -> Self {
        Self::answering(file, filled(&file["response"]["body"]))
    }

    pub fn answering(file: &Value, body: Value) -> Self {
        let status = u16::try_from(file["response"]["status"].as_u64().unwrap()).unwrap();
        let seen = Arc::new(Mutex::new(None));
        let kept = seen.clone();
        let picture = file["response"]
            .get("png")
            .is_some()
            .then(|| (png(256, 256), "\"7\""));
        let handler: Handler = Arc::new(move |request: &Request| {
            *kept.lock().unwrap() = Some(request.clone());
            match &picture {
                Some((png, etag)) => Reply {
                    headers: vec![("ETag".into(), (*etag).into())],
                    body: png.clone(),
                    ..Reply::empty(status)
                },
                None if body.is_null() => Reply::empty(status),
                None => Reply::json(status, &body),
            }
        });
        Self {
            server: Server::start(handler),
            seen,
        }
    }

    pub fn client(&self) -> AccountClient {
        AccountClient::new(&Endpoint::at(self.server.url(), Https::Optional))
    }

    /// The request the client sent equals the golden one: method, route, token and body.
    pub fn assert_sent(&self, file: &Value) {
        let request = self
            .seen
            .lock()
            .unwrap()
            .clone()
            .expect("a request was sent");
        let golden = &file["request"];
        assert_eq!(request.method, golden["method"]);
        assert_eq!(request.path, golden["path"]);
        let bearer = request.header("authorization");
        match golden.get("token") {
            Some(_) => assert_eq!(bearer, Some(format!("Bearer {TOKEN}").as_str())),
            None => assert_eq!(bearer, None),
        }
        assert_eq!(
            request.header("if-match"),
            golden["if_match"].as_str(),
            "{}",
            golden["path"]
        );
        let tag = golden["if_none_match"]
            .as_str()
            .map(|tag| format!("\"{tag}\""));
        assert_eq!(request.header("if-none-match"), tag.as_deref());
        if let Some(size) = golden.get("png") {
            assert_eq!(request.header("content-type"), Some("image/png"));
            assert_eq!(
                png_size(&request.body),
                (size[0].as_u64(), size[1].as_u64())
            );
            return;
        }
        let sent = if request.body.is_empty() {
            Value::Null
        } else {
            request.json()
        };
        let expected = golden.get("body").map_or(Value::Null, filled);
        assert_eq!(sent, expected, "{}", golden["path"]);
    }
}

/// A PNG of `width` × `height`, as a golden file's `png` sends.
pub fn png(width: u32, height: u32) -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(width, height, image::Rgba([40, 90, 160, 255]));
    let mut bytes = Vec::new();
    image::ImageEncoder::write_image(
        image::codecs::png::PngEncoder::new(&mut bytes),
        image.as_raw(),
        width,
        height,
        image::ExtendedColorType::Rgba8,
    )
    .unwrap();
    bytes
}

/// The size a PNG's header declares.
fn png_size(png: &[u8]) -> (Option<u64>, Option<u64>) {
    let read = |at: usize| {
        png.get(at..at + 4)
            .map(|b| u64::from(u32::from_be_bytes(b.try_into().unwrap())))
    };
    (read(16), read(20))
}
