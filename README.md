# status-hex

Fast CLI to look up HTTP status codes, headers, and MIME types.

## Install

```bash
cargo install status-hex
```

Or build from source:

```bash
git clone https://github.com/OWNER/status-hex.git
cd status-hex
cargo build --release
```

## Usage

```bash
# Look up a status code
status-hex 200
# => 200 OK - The request has succeeded

# Search by keyword
status-hex --search "not found"
# => 404 Not Found

# List all status codes in a class
status-hex --class 4xx

# Look up a MIME type
status-hex --mime application/json
# => application/json | .json | RFC 8259

# Look up a common response header
status-hex --header content-type
# => Content-Type | Indicates the media type of the resource
```

## Why

Manually checking MDN or RFCs for status codes, headers, and MIME types is slow.
`status-hex` gives instant answers from the terminal. Offline. No dependencies.

## Data Sources

- [IANA HTTP Status Code Registry](https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml)
- [MDN HTTP Headers](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers)
- [IANA Media Types](https://www.iana.org/assignments/media-types/media-types.xhtml)

## License

MIT
