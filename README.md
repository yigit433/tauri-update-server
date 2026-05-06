# Tauri Update Server
A self-hosted update server for [Tauri v2](https://v2.tauri.app/) applications, built with Rust and Axum.

## Features
- Compatible with Tauri v2 updater plugin
- Lightweight & fast (Rust + Axum)
- Simple JSON-based release management

## Requirements
- Rust 1.75+

## Getting Started
```bash
git clone https://github.com/yigit433/tauri-update-server
cd tauri-update-server
cargo run
```

```bash
Server starts on `http://0.0.0.0:3000` by default.
```

## Endpoints
| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/health` | Health check |
 
> More endpoints (e.g. `/releases/:target/:arch/:version`) coming soon.

## Tauri Configuration
In your `tauri.conf.json`:
 
```json
{
  "plugins": {
    "updater": {
      "endpoints": ["https://your-server.com/releases/{{target}}/{{arch}}/{{current_version}}"],
      "dialog": true,
      "pubkey": "YOUR_PUBLIC_KEY"
    }
  }
}
```

## License
Apache 2.0 — see [LICENSE](./LICENSE).