# BrowserOS のための変更（Progate/egui の browseros-<アプリ>）

storytold/egui（emilk/egui 0.37 の fork）の、各アプリ（WordCraft・DeckCraft・GridCraft）が固定しているコミットの上に、
BrowserOS の Rust の target（`wasm32-browseros-linux-musl`）で組むための変更を足したブランチ。アプリごとに
storytold/egui のコミットが違うので、ブランチもアプリごとに分ける（`browseros-wordcraft`・`browseros-deckcraft`・
`browseros-gridcraft`）。使う側（Progate/packages の browser-word などの `native/Cargo.toml`）は `[patch.crates-io]` で
このブランチのコミットを指す。0.36 のときの変更は `browseros-0.36` にある。

## 変更

### ブラウザーのファイルの口（web_sys）は `target_os = "unknown"` だけにする

`crates/egui/src/data/input/dropped_file.rs`・`raw_input.rs`・`Cargo.toml`。上流は wasm32 をすべてブラウザーとして扱い、
落とされたファイルを `DroppedFile::bytes_async`（ブラウザーは非同期でしか読めない）で読み、`web_file` で `web_sys::File`
を渡す。BrowserOS は wasm32 だが、ファイルには本物のパスがあり、`std::fs` で読める Linux の環境である。
craft-libs の fork（Progate/craft-libs の `browseros-*`）は同じ理由で `target_arch = "wasm32"` を
`all(target_arch = "wasm32", target_os = "unknown")` に絞っており、ここも絞らないと、craft-libs が実装する
`DroppedFile` の口（`bytes`）と egui が求める口（`bytes_async`）が食い違って組めない。

ブラウザーの入力に合わせた値（`InputOptions` の 1 行のスクロール量、`OperatingSystem::from_target_os`）と、
既定の書体を圧縮して埋め込むこと（`epaint_default_fonts`）は、wasm32 すべてのまま残す。BrowserOS のホイールの値は
ブラウザーから来ており、書体の圧縮は wasm を小さく保つためで、どちらも web_sys とは関係が無い。

## 上流に合わせて上げるとき

アプリの取り込みで storytold/egui の rev が変わったら、その rev を storytold から取り、該当するブランチに merge して
（rebase しない）、上の 3 ファイルの `target_arch = "wasm32"` を同じ形に絞り直す。
