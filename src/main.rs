use rust_http::parser::parse;

fn main() {
    let result = parse("GET /coffee HTTP/1.1\r\n");

    if let Some(request) = result {
        println!("Result: {request:?}");

        let request_line = request.request_line;
        let method = request_line.method;
        let target = request_line.target;
        let version = request_line.http_version;

        println!("Method:  {method}");
        println!("Target:  {target}");
        println!("Version: {version}");
    } else {
        println!("No request");
    }
}
