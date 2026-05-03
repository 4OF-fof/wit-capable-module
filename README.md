# Patchouli Module System

WIT と wasmtime component model を使った、WASI なしの最小 module システムです。

## 構成

- `wit/deps/patchouli-capabilities/capabilities.wit`: 共有する permission 単位の interface catalog
- `crates/module/fs-copy/wit/plugin.wit`: fs capability を要求する guest module の world
- `crates/module/fs-copy/wit/deps/patchouli-capabilities`: root の capability catalog への symlink
- `crates/module/static-message/wit/plugin.wit`: capability を持たない guest module の world
- `crates/module/fs-copy`: `fs/read` と `fs/write` でファイル内容をコピーする guest module
- `crates/module/static-message`: 固定文字列を返す guest module
- `crates/module/wasi-fs-read`: WASI filesystem を使うため host に拒否される guest module
- `crates/host`: `modules/*.component.wasm` を走査して component をロードする host

module は `#![no_std]` で、WASI import を使いません。

共有 WIT は permission 宣言だけを持ちます。module 側は自分の `world` で必要な capability を import します。

- `fs-read`: host が許可した読み取り API
- `fs-write`: host が許可した書き込み API
- `plugin.run`: host から plugin を起動する export

host は component の import interface を見て capability を検出します。たとえば component が `patchouli:capabilities/fs-read` を import していれば、その module は `fs/read` capability を要求しているものとして扱います。

`fs-copy` module はファイル読み書きを直接行わず、`fs-read` / `fs-write` import だけを通して host とやりとりします。

現在の host はコード内の `ALLOWED_CAPABILITIES` で許可 capability を固定しています。初期値は `fs/read` のみなので、`fs/write` を要求する module は instantiate 前に拒否されます。

host は module 固有の WIT world を登録しません。共有 capability package だけを知っており、module は component wasm を `modules/` に配置するだけで追加できます。実行対象の共通 contract は `run(input: string) -> result<string, string>` export です。

capability catalog は root の `wit/deps/patchouli-capabilities` で一元管理し、module 配下の `wit/deps` からは symlink で参照します。module 固有 WIT だけを各 module 配下に置く構成です。

host が用意した capability 以外の import は拒否されます。たとえば WASI や未知の host API を import する component は、instantiate 前に `module requested unsupported imports` で停止します。

## 実行

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-tools
cargo build -p patchouli-module-fs-copy --target wasm32-unknown-unknown --release
wasm-tools component new \
  target/wasm32-unknown-unknown/release/patchouli_module_fs_copy.wasm \
  -o target/wasm32-unknown-unknown/release/patchouli_module_fs_copy.component.wasm
mkdir -p modules
cp target/wasm32-unknown-unknown/release/patchouli_module_fs_copy.component.wasm modules/
cargo run -p patchouli-host
```

初期状態では `fs/write` が許可されていないため、次のように拒否されます。

```text
module capabilities: fs/read, fs/write
Error: module requested denied capabilities: fs/write
```

capability を持たない module の確認:

```sh
cargo build -p patchouli-module-static-message --target wasm32-unknown-unknown --release
wasm-tools component new \
  target/wasm32-unknown-unknown/release/patchouli_module_static_message.wasm \
  -o target/wasm32-unknown-unknown/release/patchouli_module_static_message.component.wasm
cp target/wasm32-unknown-unknown/release/patchouli_module_static_message.component.wasm modules/
cargo run -p patchouli-host
```

成功すると次のように表示されます。

```text
module capabilities: none
static module says hello
```

単体で実行したい場合は component path を引数に渡します。

```sh
cargo run -p patchouli-host modules/patchouli_module_static_message.component.wasm
```

WASI を使う module の拒否確認:

```sh
cargo build -p patchouli-module-wasi-fs-read --target wasm32-wasip2 --release
cp target/wasm32-wasip2/release/patchouli_module_wasi_fs_read.wasm modules/patchouli_module_wasi_fs_read.component.wasm
cargo run -p patchouli-host modules/patchouli_module_wasi_fs_read.component.wasm
```

WASI import は host が用意した capability ではないため拒否されます。

```text
module capabilities: none
Error: module requested unsupported imports: wasi:io/poll@0.2.6, ...
```

## WASI を使っていないことの確認

```sh
wasm-tools print target/wasm32-unknown-unknown/release/patchouli_module_fs_copy.component.wasm | rg wasi
```

何も表示されなければ WASI import はありません。
