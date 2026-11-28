# Bài 00 — Getting Started: Toolchain, Cargo và repo này

[English](README.md) | [Tiếng Việt](README_vi.md)

> **Thời gian:** ~1 giờ · **Yêu cầu:** đã biết lập trình bằng một ngôn ngữ nào đó · **Chạy:** `cargo test` trong thư mục này

## Mục tiêu

Sau bài này bạn có thể:

- cài toolchain Rust và thiết lập editor hỗ trợ tốt
- dùng cargo cho vòng lặp hằng ngày: check, build, run, test, fmt, clippy, doc
- mô tả cấu trúc một package Rust và cấu trúc một bài học trong repo này
- đọc lỗi compiler và tra cứu mã lỗi
- dùng trợ lý AI ở chế độ gia sư (tutor mode)

## Thay đổi tư duy

- **`cargo` là npm + pip + maven + `go` gộp làm một:** build system, package manager, test runner và công cụ tạo tài liệu.
- **Compiler khắt khe và "nói nhiều" là có chủ đích.** Nhiều bug ở ngôn ngữ khác là lỗi runtime thì trong Rust là lỗi compile. Đọc kỹ lỗi là kỹ năng cốt lõi.
- **`cargo check` là vòng phản hồi nhanh của bạn.** Nó kiểm tra kiểu mà không tạo binary; bạn sẽ chạy nó nhiều hơn hẳn `cargo build`.

## Khái niệm

### 1. Toolchain

| Công cụ | Vai trò | Tương đương gần nhất |
| --- | --- | --- |
| `rustup` | cài và cập nhật toolchain | nvm, pyenv, sdkman |
| `rustc` | compiler | javac, tsc |
| `cargo` | build, dependency, test, run | npm, pip, maven, go |
| `rustfmt` | format code | prettier, black, gofmt |
| `clippy` | linter | eslint, pylint |
| `rust-analyzer` | language server cho editor | tsserver, pylance |

Cài từ https://rustup.rs, sau đó kiểm tra:

```bash
rustc --version
cargo --version
cargo clippy --version
```

Editor: VS Code với extension `rust-analyzer` (repo này đã gợi ý sẵn), RustRover, hoặc Zed / Neovim / Helix kèm rust-analyzer.

### 2. Cargo hằng ngày

```bash
cargo new hello        # package binary mới (cargo new --lib cho library)
cargo check            # chỉ kiểm tra kiểu: phản hồi nhanh nhất
cargo build            # build debug vào target/debug
cargo run              # build + chạy
cargo test             # build + chạy test
cargo fmt              # format code
cargo clippy           # lint: bug và code chưa idiomatic
cargo doc --open       # tài liệu của code bạn VÀ mọi dependency, xem offline
cargo add rand         # thêm dependency vào Cargo.toml
cargo build --release  # build tối ưu vào target/release
```

Bản debug compile nhanh, chạy chậm hơn và panic khi tràn số nguyên. Bản release được tối ưu. Luôn đo hiệu năng trên bản release.

### 3. Cấu trúc một package

```text
hello/
├── Cargo.toml   # manifest: tên, edition, dependency (giống package.json)
├── Cargo.lock   # phiên bản chính xác đã được resolve
├── src/
│   ├── main.rs  # gốc của binary crate → file chạy được
│   └── lib.rs   # gốc của library crate → code tái sử dụng
├── tests/       # integration test: mỗi file được compile thành một crate riêng
├── examples/    # ví dụ chạy được: cargo run --example <name>
└── target/      # output của build (đã git-ignore)
```

`edition = "2024"` trong `Cargo.toml` chọn edition của ngôn ngữ. Edition là các nhóm thay đổi ngôn ngữ mà bạn chủ động chọn dùng, và crate thuộc các edition khác nhau vẫn dùng chung được với nhau. Nếu code từ blog hay AI có `extern crate` hoặc `try!`, nó được viết cho edition cũ.

### 4. Cách các bài học trong repo hoạt động

Repo là một **Cargo workspace**: mỗi bài học là một package, tất cả dùng chung một thư mục `target/`.

```text
lessons/NN-topic/
├── README.md         # bài học
├── examples/         # cargo run --example <name>
├── src/lib.rs        # phần nối dây, bạn không cần sửa
├── src/exercises.rs  # ← bài làm của bạn
├── tests/            # đặc tả: đọc để biết bài tập yêu cầu gì
└── solutions/        # lời giải tham khảo
```

```bash
cd lessons/00-getting-started
cargo test                      # test bài làm của bạn
cargo test ex02                 # chỉ chạy test có tên chứa "ex02"
cargo test --features solution  # chạy cùng bộ test với lời giải tham khảo
```

Mỗi bài tập bắt đầu bằng `todo!()`: một macro compile được nhưng panic với thông báo "not yet implemented" khi chạy. Vì vậy mọi test đều đỏ lúc đầu. Việc của bạn là làm chúng xanh.

Bạn có thể làm bài tập ngay tại đây, hoặc trong sandbox (đã git ignore) để `lessons/` giữ nguyên. Từ thư mục gốc repo:

```bash
./scripts/sandbox.sh lesson 00
cd sandbox/lessons/00-getting-started
cargo test
```

Sandbox còn có crate `scratch` để thử bất kỳ đoạn code nào. Xem [Sandbox của bạn](../../README_vi.md#sandbox-của-bạn) để chọn giữa hai cách.

### 5. Đọc lỗi compiler

Chạy ví dụ, rồi cố ý làm hỏng nó:

```bash
cargo run --example hello
```

Trong `examples/hello.rs`, đổi `let year: u32 = 2015;` thành `let year: u32 = "2015";` rồi chạy lại:

```text
error[E0308]: mismatched types
 --> lessons/00-getting-started/examples/hello.rs:6:21
  |
6 |     let year: u32 = "2015";
  |               ---   ^^^^^^ expected `u32`, found `&str`
  |               |
  |               expected due to this

For more information about this error, try `rustc --explain E0308`.
```

Cách đọc:

- `error[E0308]` — mã lỗi. `rustc --explain E0308` in ra giải thích đầy đủ kèm ví dụ.
- `-->` — file, dòng và cột.
- `^^^` — chỗ sai; `---` — lý do compiler mong đợi một thứ khác.
- Các dòng `help:` / `note:` (nếu có) thường chứa đúng cách sửa.
- Khi có nhiều lỗi, sửa lỗi **đầu tiên** trước: các lỗi sau thường là hệ quả của nó.

Hoàn tác thay đổi khi xong.

### 6. Gia sư AI của bạn

Đọc [Học Rust cùng AI](../../docs/learning-with-ai_vi.md) một lần, ngay bây giờ. Tóm tắt:

- **Claude Code:** chạy `claude` ở thư mục gốc repo. `AGENTS.md` / `CLAUDE.md` đưa nó vào tutor mode; dùng `/hint`, `/explain`, `/review`, `/quiz`.
- **Agent khác** (Cursor, Copilot, Codex...): hầu hết tự đọc `AGENTS.md`.
- **Chat AI:** dán prompt Thiết lập gia sư trong [thư viện prompt](../../docs/prompt-library_vi.md).
- **Tắt autocomplete inline** cho Rust khi làm bài tập.

## Nếu bạn đến từ ngôn ngữ khác

| Bạn đã biết | Trong Rust |
| --- | --- |
| `package.json`, `pom.xml`, `go.mod` | `Cargo.toml` |
| file lock (`package-lock.json`, `go.sum`) | `Cargo.lock` |
| `npm install x`, `pip install x`, `go get x` | `cargo add x` |
| `npm test`, `pytest`, `mvn test`, `go test` | `cargo test` |
| `node main.js`, `python main.py`, `go run .` | `cargo run` |
| eslint / prettier, black, gofmt | `cargo clippy` / `cargo fmt` |
| `node_modules`, venv | không có: source cache ở `~/.cargo`, build ra `target/` |

## Tự kiểm tra

Tự trả lời trước, rồi mới mở đáp án.

1. `cargo check` khác `cargo build` thế nào, và vì sao nên dùng `check` trong phần lớn thời gian?

   <details><summary>Đáp án</summary>

   `check` chạy phần phân tích của compiler (kiểu, borrow) nhưng bỏ qua bước sinh mã, nên nhanh hơn nhiều. Bạn chỉ cần `build` khi muốn có binary để chạy.
   </details>

2. `cargo build --release` đặt binary ở đâu?

   <details><summary>Đáp án</summary>

   Trong `target/release/`. Ở workspace này, đó là thư mục `target/` ở gốc repo, dùng chung cho mọi bài.
   </details>

3. Bạn chạy `cargo test` và một test fail với `not yet implemented`. Nghĩa là gì?

   <details><summary>Đáp án</summary>

   Hàm vẫn còn `todo!()`, thứ sẽ panic khi được gọi. Code compile bình thường, chỉ là bài tập chưa làm xong.
   </details>

4. Có nên commit `Cargo.lock` không?

   <details><summary>Đáp án</summary>

   Có. Nó giúp build tái lập được. Từ 2023, nhóm Cargo khuyến nghị mặc định commit nó, cho cả library lẫn application.
   </details>

## Bài tập

Mở `src/exercises.rs` và chạy `cargo test`.

| # | Hàm | Luyện |
| --- | --- | --- |
| ex01 | `answer` | vòng lặp sửa → test |
| ex02 | `add` | tham số và giá trị trả về |
| ex03 | `greet` | macro `format!` |
| ex04 | `count_in_range` | đã pass sẵn: làm `cargo clippy` hết cảnh báo |

```bash
cargo test           # mọi bài tập
cargo test ex03      # một bài tập
cargo clippy         # cho ex04
```

Với ex04, clippy có thể hiện cảnh báo mới sau khi bạn sửa xong các cảnh báo đầu. Cứ tiếp tục cho đến khi hết, và đảm bảo bạn hiểu từng cảnh báo — đừng chỉ chạy `cargo clippy --fix`.

## Học cùng AI

- **Luyện đọc lỗi:** làm hỏng `examples/hello.rs` theo ba cách (xoá một `;`, gõ sai tên biến, bỏ dấu `!` của `println!`) và chạy `/explain` cho từng lỗi. Giải thích của AI có khớp với `rustc --explain` không?
- **Đối chiếu công cụ:**

  ```text
  Tôi dùng <npm / maven / pip / go> hằng ngày. Hãy đối chiếu các lệnh tôi hay dùng
  sang cargo, và cho tôi biết tính năng nào của cargo không có tương đương trong công cụ của tôi.
  ```

- **Hiểu các lint:** sau ex04, hỏi "vì sao clippy thích `&[i32]` hơn `&Vec<i32>` cho tham số?"
- **Bẫy AI:** hướng dẫn cài đặt lỗi thời và code của edition cũ. Hãy tin https://rustup.rs và `edition` trong `Cargo.toml` hơn trí nhớ của AI.

## Checklist

- [ ] `cargo --version` chạy được và editor hiện kiểu được suy luận
- [ ] Tôi giải thích được khác biệt giữa `check`, `build`, `run` và `test`
- [ ] Tôi biết bài tập, test và lời giải nằm ở đâu trong mỗi bài
- [ ] Tôi tìm được mã lỗi trong thông báo của compiler và tra cứu được nó
- [ ] Công cụ AI của tôi đang ở tutor mode (đã thử `/hint` hoặc prompt Thiết lập gia sư)
- [ ] Cả 4 bài tập đều pass và `cargo clippy` sạch

## Đọc thêm

- The Rust Book, chương 1 — Getting Started: https://doc.rust-lang.org/book/ch01-00-getting-started.html
- The Cargo Book: https://doc.rust-lang.org/cargo/
- The Edition Guide: https://doc.rust-lang.org/edition-guide/
- Danh sách lint của Clippy: https://rust-lang.github.io/rust-clippy/

**Bài tiếp theo:** [Bài 01 — Syntax Tour](../01-syntax-tour/README_vi.md)
