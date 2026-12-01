# fp web patcher

A web app that patches [fp](https://github.com/jcog/fp) for N64, Wii and Wii U.

## Supported Inputs

### N64

All N64 ROM formats (`.z64`, `.n64`, `.v64`)

## Wii

Paper Mario (US) or Mario Story (JP) `.wad`

## Wii U

`.zip` or `.tar` containing decrypted Paper Mario or Mario Story files (must contain `code`, `content`, and `meta` folders)

## Building

### Prerequisites

- [Rust](https://rustup.rs/) with wasm target:
  `rustup target add wasm32-unknown-unknown`
- [wasm-pack](https://github.com/wasm-bindgen/wasm-pack)
- Node and pnpm

### Getting started

```sh
pnpm install
pnpm build:wasm   # builds fp patching code (wasm/)
pnpm dev          # starts the web server

pnpm check    # type checking with svelte-check and tsc
pnpm lint     # eslint checks
pnpm format   # format frontend code
```

## License

[MIT](LICENSE)
