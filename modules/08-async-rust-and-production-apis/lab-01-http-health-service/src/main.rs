use std::future::Future;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

async fn async_service_name() -> &'static str {
    "rust-academy"
}

async fn async_health_payload() -> String {
    let service = async_service_name().await;
    format!(r#"{{"status":"ok","service":"{service}"}}"#)
}

/// Minimal single-future executor demonstrating how `Future::poll` drives `async fn`.
fn block_on<F: Future>(future: F) -> F::Output {
    fn noop_raw_waker() -> RawWaker {
        fn no_op(_: *const ()) {}
        fn clone(_: *const ()) -> RawWaker {
            noop_raw_waker()
        }
        static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, no_op, no_op, no_op);
        RawWaker::new(std::ptr::null(), &VTABLE)
    }

    // SAFETY: `noop_raw_waker` uses a static vtable with no-op functions and null data.
    let waker = unsafe { Waker::from_raw(noop_raw_waker()) };
    let mut cx = Context::from_waker(&waker);
    let mut pinned = std::pin::pin!(future);

    loop {
        match Pin::as_mut(&mut pinned).poll(&mut cx) {
            Poll::Ready(val) => return val,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn route_request(request_line: &str) -> (&'static str, String) {
    if request_line.starts_with("GET /health ") {
        ("200 OK", block_on(async_health_payload()))
    } else {
        ("404 NOT FOUND", r#"{"error":"not_found"}"#.to_string())
    }
}

fn handle_connection(mut stream: TcpStream) {
    let reader = BufReader::new(&stream);
    let request_line = reader.lines().next().and_then(Result::ok).unwrap_or_default();
    let (status, body) = route_request(&request_line);

    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").expect("failed to bind port 7878");
    println!("Listening on http://127.0.0.1:7878/health");
    for stream in listener.incoming().flatten() {
        handle_connection(stream);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_async_health_payload() {
        let payload = block_on(async_health_payload());
        assert_eq!(payload, r#"{"status":"ok","service":"rust-academy"}"#);
    }

    #[test]
    fn test_health_route() {
        let (status, body) = route_request("GET /health HTTP/1.1");
        assert_eq!(status, "200 OK");
        assert_eq!(body, r#"{"status":"ok","service":"rust-academy"}"#);
    }

    #[test]
    fn test_not_found_route() {
        let (status, body) = route_request("GET /unknown HTTP/1.1");
        assert_eq!(status, "404 NOT FOUND");
        assert_eq!(body, r#"{"error":"not_found"}"#);
    }
}
