use std::collections::HashMap;
use std::env;

fn build_status_map() -> HashMap<u16, (&'static str, &'static str)> {
    HashMap::from([
        (100, ("Continue", "The server has received the request headers")),
        (101, ("Switching Protocols", "The server is switching protocols as requested")),
        (102, ("Processing", "The server is processing the request but no response is available yet")),
        (103, ("Early Hints", "Used to return some response headers before final response")),
        (200, ("OK", "The request has succeeded")),
        (201, ("Created", "The request has been fulfilled and a new resource created")),
        (202, ("Accepted", "The request has been accepted for processing")),
        (203, ("Non-Authoritative Information", "The request was successful but content may be from a third-party copy")),
        (204, ("No Content", "The request was successful but there is no content to send back")),
        (205, ("Reset Content", "The request was successful; reset the document view")),
        (206, ("Partial Content", "The server is delivering only part of the resource due to a range header")),
        (207, ("Multi-Status", "Provides status for multiple independent operations (WebDAV)")),
        (208, ("Already Reported", "Members of a DAV binding have already been enumerated")),
        (226, ("IM Used", "The server has fulfilled a GET request for the resource (Delta encoding)")),
        (300, ("Multiple Choices", "The request has more than one possible response")),
        (301, ("Moved Permanently", "The URL of the requested resource has been changed permanently")),
        (302, ("Found", "The URI of requested resource has been changed temporarily")),
        (303, ("See Other", "The response can be found under a different URI using GET")),
        (304, ("Not Modified", "The resource has not been modified since the last request")),
        (305, ("Use Proxy", "The requested resource is available only through a proxy (deprecated)")),
        (307, ("Temporary Redirect", "The request should be repeated with another URI temporarily")),
        (308, ("Permanent Redirect", "The request and all future requests should be repeated using another URI")),
        (400, ("Bad Request", "The server could not understand the request due to invalid syntax")),
        (401, ("Unauthorized", "Authentication is required and has failed or not been provided")),
        (402, ("Payment Required", "Reserved for future use; originally for digital cash systems")),
        (403, ("Forbidden", "The server understood the request but refuses to authorize it")),
        (404, ("Not Found", "The server cannot find the requested resource")),
        (405, ("Method Not Allowed", "The request method is not supported for the requested resource")),
        (406, ("Not Acceptable", "The resource cannot generate content matching the Accept headers")),
        (407, ("Proxy Authentication Required", "Authentication with the proxy is required")),
        (408, ("Request Timeout", "The server timed out waiting for the request")),
        (409, ("Conflict", "The request conflicts with the current state of the resource")),
        (410, ("Gone", "The resource has been permanently removed from the server")),
        (411, ("Length Required", "The server requires a Content-Length header")),
        (412, ("Precondition Failed", "A precondition in the request header evaluated to false")),
        (413, ("Payload Too Large", "The request payload is larger than the server is willing to process")),
        (414, ("URI Too Long", "The URI provided was too long for the server to process")),
        (415, ("Unsupported Media Type", "The media format of the requested data is not supported")),
        (416, ("Range Not Satisfiable", "The range specified in the Range header cannot be fulfilled")),
        (417, ("Expectation Failed", "The expectation in the Expect header cannot be met")),
        (418, ("I'm a Teapot", "The server refuses to brew coffee with a teapot (RFC 2324)")),
        (421, ("Misdirected Request", "The request was directed at a server that cannot produce a response")),
        (422, ("Unprocessable Entity", "The request was well-formed but unable to be followed due to semantic errors")),
        (423, ("Locked", "The resource that is being accessed is locked (WebDAV)")),
        (424, ("Failed Dependency", "The request failed due to failure of a previous request (WebDAV)")),
        (425, ("Too Early", "The server is unwilling to risk processing a request that might be replayed")),
        (426, ("Upgrade Required", "The server refuses to perform the request using the current protocol")),
        (428, ("Precondition Required", "The origin server requires the request to be conditional")),
        (429, ("Too Many Requests", "The user has sent too many requests in a given amount of time")),
        (431, ("Request Header Fields Too Large", "The server is unwilling to process the request because headers are too large")),
        (451, ("Unavailable For Legal Reasons", "The resource is unavailable due to legal reasons")),
        (500, ("Internal Server Error", "The server encountered an unexpected condition")),
        (501, ("Not Implemented", "The server does not support the functionality required")),
        (502, ("Bad Gateway", "The server received an invalid response from an upstream server")),
        (503, ("Service Unavailable", "The server is not ready to handle the request (overloaded or down for maintenance)")),
        (504, ("Gateway Timeout", "The upstream server failed to send a request in time")),
        (505, ("HTTP Version Not Supported", "The HTTP version used in the request is not supported")),
        (506, ("Variant Also Negotiates", "Transparent content negotiation for the request results in a circular reference")),
        (507, ("Insufficient Storage", "The server is unable to store the representation needed (WebDAV)")),
        (508, ("Loop Detected", "The server detected an infinite loop while processing the request (WebDAV)")),
        (510, ("Not Extended", "Further extensions to the request are required for the server to fulfill it")),
        (511, ("Network Authentication Required", "The client needs to authenticate to gain network access")),
    ])
}

fn build_mime_map() -> HashMap<&'static str, (&'static str, &'static str)> {
    HashMap::from([
        ("application/json", ("json", "RFC 8259")),
        ("application/xml", ("xml", "RFC 7303")),
        ("application/pdf", ("pdf", "RFC 8118")),
        ("application/zip", ("zip", "IANA")),
        ("application/gzip", ("gz", "RFC 6713")),
        ("application/javascript", ("js", "RFC 9239")),
        ("application/wasm", ("wasm", "W3C")),
        ("application/octet-stream", ("bin", "RFC 2046")),
        ("application/x-www-form-urlencoded", ("", "HTML5")),
        ("application/graphql", ("graphql", "GraphQL Foundation")),
        ("application/grpc", ("", "gRPC")),
        ("text/html", ("html", "RFC 2854")),
        ("text/css", ("css", "RFC 2318")),
        ("text/plain", ("txt", "RFC 2046")),
        ("text/csv", ("csv", "RFC 4180")),
        ("text/markdown", ("md", "RFC 7763")),
        ("text/xml", ("xml", "RFC 3023")),
        ("image/png", ("png", "RFC 2083")),
        ("image/jpeg", ("jpg", "RFC 2046")),
        ("image/gif", ("gif", "RFC 2046")),
        ("image/svg+xml", ("svg", "SVG 1.1")),
        ("image/webp", ("webp", "RFC 6386")),
        ("image/avif", ("avif", "AVIF Spec")),
        ("audio/mpeg", ("mp3", "RFC 3003")),
        ("audio/ogg", ("ogg", "RFC 5334")),
        ("audio/webm", ("weba", "WebM")),
        ("video/mp4", ("mp4", "RFC 6381")),
        ("video/webm", ("webm", "WebM")),
        ("font/woff2", ("woff2", "WOFF2 Spec")),
        ("font/woff", ("woff", "WOFF 1.0")),
    ])
}

fn build_header_map() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        ("accept", "Content types the client can handle"),
        ("accept-encoding", "Content encodings the client supports (gzip, br, etc.)"),
        ("accept-language", "Preferred natural language for the response"),
        ("authorization", "Authentication credentials for HTTP authentication"),
        ("cache-control", "Directives for caching mechanisms in requests and responses"),
        ("connection", "Control options for the current connection (keep-alive, close)"),
        ("content-disposition", "Indicates if content should be displayed inline or as attachment"),
        ("content-encoding", "Compression algorithm applied to the body (gzip, br)"),
        ("content-length", "Size of the body in octets (8-bit bytes)"),
        ("content-type", "Media type of the body (application/json, text/html, etc.)"),
        ("cookie", "Previously stored HTTP cookies sent by the server"),
        ("date", "Timestamp when the message was originated"),
        ("etag", "Identifier for a specific version of a resource"),
        ("host", "Domain name and port number of the target server"),
        ("if-modified-since", "Conditional: only send resource if modified since date"),
        ("if-none-match", "Conditional: only send resource if ETag does not match"),
        ("last-modified", "Timestamp when the resource was last modified"),
        ("location", "URL to redirect a page to (used with 3xx status codes)"),
        ("origin", "Origin of the request (scheme, host, port) for CORS"),
        ("proxy-authenticate", "Authentication method to use for proxy access"),
        ("range", "Range of bytes requested from the resource"),
        ("referer", "URL of the page that made the request"),
        ("retry-after", "How long to wait before making a follow-up request"),
        ("server", "Software information about the origin server"),
        ("set-cookie", "Send cookies from the server to the user agent"),
        ("strict-transport-security", "Force HTTPS for a specified time (HSTS)"),
        ("transfer-encoding", "Encoding used to safely transfer the body (chunked)"),
        ("user-agent", "Information about the user agent (browser, OS)"),
        ("vary", "Tells caches which request headers affect the response"),
        ("x-content-type-options", "Prevents MIME sniffing (usually nosniff)"),
        ("x-frame-options", "Controls whether page can be in iframe (DENY, SAMEORIGIN)"),
        ("x-xss-protection", "Enables XSS filtering in older browsers"),
        ("access-control-allow-origin", "Which origins may access the resource (CORS)"),
        ("access-control-allow-methods", "Allowed HTTP methods for CORS"),
        ("access-control-allow-headers", "Allowed request headers for CORS"),
        ("access-control-max-age", "How long CORS preflight results can be cached"),
    ])
}

fn search_statuses(map: &HashMap<u16, (&str, &str)>, query: &str) {
    let q = query.to_lowercase();
    let mut results: Vec<_> = map.iter()
        .filter(|(_, (phrase, _))| phrase.to_lowercase().contains(&q))
        .collect();
    results.sort_by_key(|(code, _)| **code);

    if results.is_empty() {
        println!("No status codes matching '{}'", query);
    } else {
        for (code, (phrase, desc)) in results {
            println!("  {} {} — {}", code, phrase, desc);
        }
    }
}

fn list_class(map: &HashMap<u16, (&str, &str)>, class: &str) {
    let prefix: u16 = match class {
        "1xx" => 100,
        "2xx" => 200,
        "3xx" => 300,
        "4xx" => 400,
        "5xx" => 500,
        _ => {
            eprintln!("Unknown class '{}'. Use 1xx, 2xx, 3xx, 4xx, 5xx.", class);
            return;
        }
    };

    let mut codes: Vec<_> = map.iter()
        .filter(|(code, _)| **code >= prefix && **code < prefix + 100)
        .collect();
    codes.sort_by_key(|(code, _)| **code);

    for (code, (phrase, desc)) in codes {
        println!("  {} {} — {}", code, phrase, desc);
    }
}

fn lookup_code(map: &HashMap<u16, (&str, &str)>, code: u16) {
    match map.get(&code) {
        Some((phrase, desc)) => println!("{} {} — {}", code, phrase, desc),
        None => println!("Unknown status code: {}", code),
    }
}

fn lookup_mime(map: &HashMap<&str, (&str, &str)>, query: &str) {
    let q = query.to_lowercase();
    let mut found = false;
    for (mime, (ext, source)) in map {
        if mime.to_lowercase().contains(&q) || ext.to_lowercase().contains(&q) {
            println!("  {} | .{} | {}", mime, ext, source);
            found = true;
        }
    }
    if !found {
        println!("No MIME type matching '{}'", query);
    }
}

fn lookup_header(map: &HashMap<&str, &str>, name: &str) {
    let q = name.to_lowercase();
    let mut found = false;
    for (hdr, desc) in map {
        if hdr.to_lowercase().contains(&q) {
            println!("  {} — {}", hdr, desc);
            found = true;
        }
    }
    if !found {
        println!("No header matching '{}'", name);
    }
}

fn print_usage() {
    println!("status-hex — HTTP status codes, headers & MIME types lookup\n");
    println!("USAGE:");
    println!("  status-hex <code>              Look up a status code (e.g. 200, 404)");
    println!("  status-hex --search <query>    Search status codes by keyword");
    println!("  status-hex --class <1xx-5xx>   List all status codes in a class");
    println!("  status-hex --mime <query>      Look up a MIME type");
    println!("  status-hex --header <name>     Look up a response header");
    println!("  status-hex --all               List all known status codes");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let statuses = build_status_map();
    let mimes = build_mime_map();
    let headers = build_header_map();

    if args.len() < 2 {
        print_usage();
        return;
    }

    match args[1].as_str() {
        "--help" | "-h" => print_usage(),
        "--search" | "-s" => {
            if args.len() < 3 {
                eprintln!("Usage: status-hex --search <query>");
                return;
            }
            search_statuses(&statuses, &args[2]);
        }
        "--class" | "-c" => {
            if args.len() < 3 {
                eprintln!("Usage: status-hex --class <1xx|2xx|3xx|4xx|5xx>");
                return;
            }
            list_class(&statuses, &args[2]);
        }
        "--mime" | "-m" => {
            if args.len() < 3 {
                eprintln!("Usage: status-hex --mime <query>");
                return;
            }
            lookup_mime(&mimes, &args[2]);
        }
        "--header" | "-H" => {
            if args.len() < 3 {
                eprintln!("Usage: status-hex --header <name>");
                return;
            }
            lookup_header(&headers, &args[2]);
        }
        "--all" | "-a" => {
            let mut codes: Vec<_> = statuses.iter().collect();
            codes.sort_by_key(|(code, _)| **code);
            for (code, (phrase, desc)) in codes {
                println!("  {} {} — {}", code, phrase, desc);
            }
        }
        other => {
            match other.parse::<u16>() {
                Ok(code) => lookup_code(&statuses, code),
                Err(_) => eprintln!("Invalid status code '{}'. Use --help for usage.", other),
            }
        }
    }
}
