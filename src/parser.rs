const CRLF: &str = "\r\n";

#[derive(Debug)]
pub struct Request {
    pub request_line: RequestLine,
}

#[derive(Debug)]
pub struct RequestLine {
    pub method: String,
    pub target: String,
    pub http_version: String,
}

pub fn parse(raw_request: &str) -> Option<Request> {
    if let Some((raw_line, _)) = raw_request.split_once(CRLF) {
        let request_line = match parse_request_line(raw_line) {
            Some(line) => line,
            None => return None,
        };

        return Some(Request {
            request_line: request_line,
        });
    }

    return None;
}

fn parse_request_line(raw_line: &str) -> Option<RequestLine> {
    let mut parts = raw_line.split(" ");

    let method = match parts.next() {
        Some(part) => part,
        None => return None,
    };

    let target = match parts.next() {
        Some(part) => part,
        None => return None,
    };

    let http_version = match parts.next() {
        Some(part) => part,
        None => return None,
    };

    Some(RequestLine {
        method: String::from(method),
        target: String::from(target),
        http_version: String::from(http_version),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_line_parsing() {
        let maybe_result =
            parse("GET /coffee HTTP/1.1\r\nHost: localhost:123\r\nAccept: */*\r\n\r\n");

        let request = match maybe_result {
            Some(request) => request,
            None => {
                assert!(false);
                return;
            }
        };

        let request_line = request.request_line;
        assert_eq!(request_line.method, "GET");
        assert_eq!(request_line.target, "/coffee");
        assert_eq!(request_line.http_version, "HTTP/1.1");
    }
}
