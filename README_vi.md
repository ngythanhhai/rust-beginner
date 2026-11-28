# Rust Beginner

**Học Rust dành cho lập trình viên — AI là gia sư, compiler là trọng tài.**

[English](README.md) | [Tiếng Việt](README_vi.md)

Khoá học Rust thực hành dành cho lập trình viên đã code bằng ngôn ngữ khác (JavaScript/TypeScript, Python, Java, C#, Go...). Khoá học bỏ qua phần "biến là gì" và dành thời gian cho những gì làm Rust khác biệt — ownership, borrowing, trait, hệ thống kiểu, fearless concurrency. Song song đó, khoá học dạy bạn dùng AI để học nhanh hơn **mà không để AI suy nghĩ thay bạn**.

## Khoá học dành cho ai?

- **Dành cho:** lập trình viên từ junior đến senior mới bắt đầu với Rust. Bạn đã viết được chương trình, dùng được git và terminal, và biết các cấu trúc dữ liệu cơ bản.
- **Không dành cho:** người học ngôn ngữ lập trình đầu tiên, hoặc người mới chuyển ngành sang lập trình. Hãy học nền tảng lập trình với một ngôn ngữ bất kỳ trước, rồi quay lại đây.

## Cách học

Mỗi bài học là một package Cargo nhỏ:

| Thành phần | Mục đích |
| --- | --- |
| `README.md` | khái niệm, giải thích bằng cách đối chiếu với ngôn ngữ bạn đã biết |
| `examples/` | đoạn code chạy được để chạy, sửa và phá |
| `src/exercises.rs` | bài làm của bạn: thay từng `todo!()` |
| `tests/` | đặc tả: `cargo test` cho biết khi nào bạn làm xong |
| `solutions/` | lời giải tham khảo, để xem sau khi test đã pass |

Mọi bài học đều theo cùng một vòng lặp:

1. **Đọc và đoán** — trả lời các câu "Tự kiểm tra" trước khi mở đáp án.
2. **Chạy và phá** các ví dụ; đọc lỗi compiler.
3. **Làm** bài tập. Bí? Leo thang gợi ý cùng AI, từng nấc một.
4. **Review** — test xanh, rồi nhờ AI review code, rồi so sánh với lời giải.
5. **Củng cố** — AI quiz, checklist, ba dòng ghi chép.

> Compiler là trọng tài. AI là gia sư. Bạn là người viết code.

Phương pháp đầy đủ có trong [Học Rust cùng AI](docs/learning-with-ai_vi.md).

## Bắt đầu nhanh

1. Cài Rust: https://rustup.rs
2. Fork repo này để có thể commit tiến độ của bạn, rồi clone bản fork:

```bash
git clone https://github.com/<your-username>/rust-beginner.git
cd rust-beginner/lessons/00-getting-started
cargo test
```

3. Mở [lessons/00-getting-started/README_vi.md](lessons/00-getting-started/README_vi.md) và bắt đầu.

## Sandbox của bạn

`sandbox/` là thư mục riêng của bạn để chạy và viết code, đã được git ignore. Không có gì trong đó bị commit, và nó là một Cargo workspace riêng, nên không ảnh hưởng tới các bài học, file `Cargo.lock` đã commit hay CI.

```bash
./scripts/sandbox.sh              # tạo sandbox/ kèm crate scratch
./scripts/sandbox.sh lesson 01    # copy code của bài 01 vào sandbox/lessons/
./scripts/sandbox.sh new my-idea  # crate mới cho thử nghiệm lớn hơn
```

```text
sandbox/
├── Cargo.toml                # workspace riêng: Cargo.lock riêng, target/ riêng
├── scratch/                  # thử nghiệm nhanh (xem bên dưới)
├── lessons/01-syntax-tour/   # bản copy của một bài: làm bài tập ở đây
└── my-idea/                  # bất cứ thứ gì bạn tạo bằng cargo new
```

Trong `sandbox/scratch`: sửa `src/main.rs` rồi `cargo run`, hoặc mỗi thử nghiệm một file `src/bin/<name>.rs` rồi `cargo run --bin <name>`. `cargo add` ở đó chỉ thay đổi sandbox.

Hai cách làm bài tập:

- **Trong `lessons/` của bản fork:** tiến độ được commit lên GitHub, nhưng khi bài học ở repo gốc được cập nhật thì có thể conflict với phần bạn đã sửa.
- **Trong `sandbox/lessons/`:** `lessons/` giữ nguyên, nên `git pull` luôn chạy êm; bài làm chỉ nằm trên máy bạn. Nếu bạn là người duy trì repo này, luôn làm theo cách này để lời giải của bạn không lọt vào bài tập.

Nếu editor không hiện kiểu hay lỗi trong các file của sandbox, hãy mở `sandbox/` ở một cửa sổ riêng (`code sandbox`): rust-analyzer có thể chỉ load workspace của khoá học.

## Học cùng AI

Repo được cấu hình để trợ lý AI đóng vai gia sư, không phải máy sinh lời giải:

- [`AGENTS.md`](AGENTS.md) — quy tắc gia sư mà hầu hết công cụ AI coding đều đọc (Claude Code, Cursor, GitHub Copilot, Codex, Gemini CLI...).
- [`CLAUDE.md`](CLAUDE.md) và [`.claude/commands/`](.claude/commands/) — slash command cho Claude Code:

| Lệnh | Dùng khi |
| --- | --- |
| `/hint 01 ex05` | bạn bí ở một bài tập |
| `/explain E0382` | chưa hiểu một lỗi compiler hoặc khái niệm |
| `/review 01` | test của bạn đã pass |
| `/quiz 01` | bạn học xong một bài |

- [Thư viện prompt](docs/prompt-library_vi.md) — cùng quy trình đó dưới dạng prompt copy-paste cho mọi AI chat.

## Lộ trình

Khoảng 12 tuần, mỗi bài 1–2 buổi tối. Chi tiết từng bài: [chương trình học](docs/curriculum_vi.md).

**Phase 0 — Khởi động**

| # | Bài | Chủ đề | Trạng thái |
| --- | --- | --- | --- |
| 00 | [Getting started](lessons/00-getting-started/README_vi.md) | toolchain, cargo, lỗi compiler, thiết lập AI | Sẵn sàng |

**Phase 1 — Nền tảng: cách nghĩ của Rust**

| # | Bài | Chủ đề | Trạng thái |
| --- | --- | --- | --- |
| 01 | [Syntax tour](lessons/01-syntax-tour/README_vi.md) | binding, kiểu, expression, điều khiển luồng | Sẵn sàng |
| 02 | Ownership | move, `Copy`/`Clone`, `Drop` | Dự kiến |
| 03 | Borrowing & slices | `&`, `&mut`, `String` và `&str` | Dự kiến |
| 04 | Structs & methods | `impl`, `self`, `derive` | Dự kiến |
| 05 | Enums & pattern matching | `Option`, `match`, `if let` | Dự kiến |
| 06 | Collections | `Vec`, `String`, `HashMap` | Dự kiến |
| 07 | Error handling | `Result`, `?`, lỗi tự định nghĩa | Dự kiến |
| 08 | Modules & crates | `mod`, `pub`, `use`, workspace | Dự kiến |
| P1 | Project: `todo-cli` | toàn bộ phase 1 | Dự kiến |

**Phase 2 — Trừu tượng hoá & hệ thống kiểu**

| # | Bài | Chủ đề | Trạng thái |
| --- | --- | --- | --- |
| 09 | Generics | kiểu generic, monomorphization | Dự kiến |
| 10 | Traits | bound, `impl Trait`, `dyn Trait` | Dự kiến |
| 11 | Lifetimes | chú thích, elision, `'static` | Dự kiến |
| 12 | Closures & iterators | `Fn*`, adapter, `collect` | Dự kiến |
| 13 | Testing & documentation | unit, integration, doc test | Dự kiến |
| 14 | Smart pointers | `Box`, `Rc`, `RefCell`, `Weak` | Dự kiến |
| P2 | Project: `expr-calc` | toàn bộ phase 2 | Dự kiến |

**Phase 3 — Concurrency & Rust trong production**

| # | Bài | Chủ đề | Trạng thái |
| --- | --- | --- | --- |
| 15 | Concurrency | thread, channel, `Arc<Mutex>`, `Send`/`Sync` | Dự kiến |
| 16 | Async Rust | `Future`, `async`/`await`, tokio | Dự kiến |
| 17 | Macros | `macro_rules!`, tổng quan proc macro | Dự kiến |
| 18 | Unsafe & FFI | raw pointer, abstraction an toàn, Miri | Dự kiến |
| 19 | Idiomatic & performant Rust | thiết kế API, pattern, benchmark | Dự kiến |
| P3 | Project: `kv-server` | toàn bộ phase 3 | Dự kiến |

## Cấu trúc repo

Mỗi file hướng dẫn `X.md` đều có bản tiếng Việt `X_vi.md`.

```text
rust-beginner/
├── README.md                  # bạn đang ở đây
├── AGENTS.md                  # quy tắc gia sư cho trợ lý AI
├── CLAUDE.md                  # điểm vào cho Claude Code (import AGENTS.md)
├── CONTRIBUTING.md
├── LICENSE, LICENSE-CONTENT   # MIT (code), CC BY 4.0 (nội dung)
├── Cargo.toml                 # workspace: lessons/*, projects/*
├── .claude/commands/          # /hint /explain /review /quiz /new-lesson
├── docs/
│   ├── curriculum.md          # đề cương: phạm vi của từng bài và project
│   ├── learning-with-ai.md    # phương pháp: vòng lặp, thang gợi ý, bẫy AI
│   └── prompt-library.md      # prompt copy-paste cho mọi AI chat
├── lessons/
│   └── NN-topic/
│       ├── README.md          # bài học
│       ├── examples/          # cargo run --example <name>
│       ├── src/exercises.rs   # code của bạn
│       ├── tests/             # cargo test
│       └── solutions/         # cargo test --features solution
├── projects/                  # mỗi phase một project tổng hợp
├── sandbox/                   # git-ignore, của riêng bạn: ./scripts/sandbox.sh
├── templates/lesson/          # khung cho bài học mới
└── scripts/                   # sandbox.sh, new-lesson.sh, check.sh, check-i18n.sh
```

## Đóng góp

Mọi đóng góp đều được hoan nghênh: sửa lỗi, bài học mới, bản dịch, bài tập hay hơn. Xem [CONTRIBUTING_vi.md](CONTRIBUTING_vi.md).

## Giấy phép

- **Code** (các file `.rs`, `.toml`, `.sh`, `.yml` và `.json`): [MIT License](LICENSE).
- **Nội dung** (mọi file `.md`): [CC BY 4.0](LICENSE-CONTENT). Các đoạn code nằm trong file `.md` cũng được dùng theo MIT License.

Bạn được dùng lại và chỉnh sửa tài liệu, kể cả cho mục đích thương mại, miễn là ghi nguồn, ví dụ: "Dựa trên Rust Beginner của Hai Nguyen, https://github.com/ngythanhhai/rust-beginner (CC BY 4.0)".

Văn bản pháp lý của hai giấy phép chỉ có bản tiếng Anh; bản tiếng Anh là bản có hiệu lực.
