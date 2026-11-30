# Rust + Go Hybrid Application

A small hybrid application where Rust and Go each run an independent HTTP server and share one JSON file.

| Service | Tech | Port | Endpoint | Responsibility |
|---|---|---|---|---|
| `rust-fetch` | Rust, Axum | 8081 | `GET /fetch` | Fetches posts 1 and 2 concurrently and writes `data/posts.json` |
| `go-serve` | Go, `net/http` | 8080 | `GET /serve` | Reads `data/posts.json` and returns it as JSON |

## Project structure

```
hybrid-assignment/
├── README.md
├── .gitignore
├── data/
│   └── .gitkeep              # posts.json is generated here
├── rust-fetch/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs           # startup
│       ├── config.rs         # port, URLs, file path
│       ├── routes.rs         # router
│       ├── handlers.rs       # GET /fetch handler
│       ├── services.rs       # concurrent upstream requests
│       ├── storage.rs        # writes data/posts.json
│       ├── models.rs         # Post struct
│       └── error.rs          # error type and HTTP mapping
└── go-serve/
    ├── go.mod
    ├── cmd/server/main.go    # startup
    └── internal/
        ├── config/           # port, file path
        ├── handlers/         # GET /serve handler
        ├── storage/          # reads data/posts.json
        └── httputil/         # JSON response helpers
```

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable, installed via rustup)
- [Go](https://go.dev/dl/) 1.21 or newer
- Internet access (Rust calls `jsonplaceholder.typicode.com`)

Verify your installs:

```bash
rustc --version
cargo --version
go version
```

## Install

Clone the repository

Download and build the Rust dependencies:

```bash
cd rust-fetch
cargo build
cd ..
```

The Go service uses only the standard library, so it needs no install step.

## Run

Both services use the relative path `../data/posts.json`, so **start each one from inside its own folder**.

### 1. Start the Rust server (port 8081)

```bash
cd rust-fetch
cargo run
```

Expected output: `rust-fetch listening on 0.0.0.0:8081`

### 2. Populate the data file

In a second terminal:

```bash
curl http://localhost:8081/fetch
```

This fetches both posts concurrently and creates `data/posts.json`.

### 3. Start the Go server (port 8080)

In a third terminal:

```bash
cd go-serve
go run ./cmd/server
```