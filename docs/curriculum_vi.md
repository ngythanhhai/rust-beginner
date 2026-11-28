# Chương trình học

[English](curriculum.md) | [Tiếng Việt](curriculum_vi.md)

Đề cương của toàn bộ khoá học. Mỗi bài gồm: **nội dung** bài học, **thay đổi tư duy** mà một lập trình viên đến từ ngôn ngữ khác cần có, và **luyện với AI** những gì.

Với người viết bài, đây là "hợp đồng phạm vi": bài tập của một bài chỉ được dùng kiến thức của bài đó và các bài trước. Kiến thức của bài sau chỉ xuất hiện dưới dạng gợi mở (teaser).

- **Đối tượng:** lập trình viên đã biết lập trình (từ junior trở lên). Khoá học không giải thích biến, vòng lặp hay class là gì; chỉ giải thích Rust khác ở đâu.
- **Tốc độ:** khoảng 1 bài cho 1–2 buổi tối, tổng cộng ~12 tuần. Phase 1 là đoạn dốc nhất: đừng vội ở bài 02–03.

## Phase 0 — Khởi động (tuần 1)

### 00 · Getting started

- **Nội dung:** rustup và toolchain, quy trình cargo (check, build, run, test, fmt, clippy, doc), cấu trúc package, edition, cách các bài trong repo hoạt động, đọc lỗi compiler.
- **Tư duy:** compiler của Rust khắt khe và "nói nhiều" là có chủ đích. Đọc lỗi là kỹ năng cốt lõi, không phải việc phiền phức.
- **Luyện với AI:** bật tutor mode; nhờ AI giải mã những lỗi compiler đầu tiên.

## Phase 1 — Nền tảng: cách nghĩ của Rust (tuần 1–4)

### 01 · Syntax tour

- **Nội dung:** binding, `mut`, shadowing, `const`; số nguyên, số thực, `char`, `bool`, tuple, array; chuyển kiểu tường minh (`as`, `From`, `TryFrom`); tràn số (overflow); hàm; expression và statement; `if`, `loop`, `while`, `for`, label; macro định dạng chuỗi.
- **Tư duy:** mặc định là bất biến, (gần như) mọi thứ là expression, không có chuyển kiểu ngầm.
- **Luyện với AI:** đối chiếu cú pháp với ngôn ngữ bạn biết; chất vấn mọi phép `as` mà AI đề xuất.

### 02 · Ownership

- **Nội dung:** stack và heap, các quy tắc ownership, move semantics, `Copy` và `Clone`, `Drop` và RAII, ownership khi truyền tham số và trả về giá trị.
- **Tư duy:** mỗi giá trị có đúng một owner và phép gán có thể *move* nó đi. Không có garbage collector, không `free` thủ công.
- **Luyện với AI:** luyện đoán lỗi (E0382); nhờ AI vẽ dòng thời gian ownership của code bạn viết.

### 03 · Borrowing & slices

- **Nội dung:** `&` và `&mut`, quy tắc "nhiều người đọc XOR một người ghi", non-lexical lifetimes, slice, `String` và `&str`, vì sao dangling reference không thể compile.
- **Tư duy:** reference là "khoản mượn" được kiểm tra lúc compile, không phải con trỏ bạn tự quản lý.
- **Luyện với AI:** giải thích E0499 / E0502 / E0506; không chấp nhận `.clone()` là cách sửa mặc định.

### 04 · Structs & methods

- **Nội dung:** struct có tên trường, tuple struct, unit struct; khối `impl`; `self`, `&self`, `&mut self`; associated function và hàm khởi tạo `new`; `#[derive(Debug, Clone, PartialEq)]`; struct update syntax.
- **Tư duy:** dữ liệu (`struct`) và hành vi (`impl`) tách riêng; không có kế thừa, không có từ khoá constructor, không có trường null.
- **Luyện với AI:** "class Java/C#/TS này viết bằng Rust thế nào?" — rồi chất vấn lại câu trả lời.

### 05 · Enums & pattern matching

- **Nội dung:** enum mang dữ liệu (sum type), `Option<T>`, `match` và tính đầy đủ (exhaustiveness), `if let`, `let else`, `matches!`, guard, binding `@`, destructuring dữ liệu lồng nhau.
- **Tư duy:** không có null — "không có giá trị" là một kiểu. Làm cho trạng thái sai không thể biểu diễn được.
- **Luyện với AI:** mô hình hoá một domain (trạng thái thanh toán, hình học, lệnh) bằng enum rồi nhờ AI review.

### 06 · Collections

- **Nội dung:** `Vec<T>`; `String` là UTF-8 và vì sao không có `s[i]`; `HashMap` và entry API; `HashSet`; duyệt collection khi đang borrow; các lỗi borrow hay gặp với collection.
- **Tư duy:** string là các byte UTF-8, không phải mảng ký tự; sửa collection khi đang giữ reference vào nó sẽ bị từ chối.
- **Luyện với AI:** khám phá API ("method nào của `Vec` làm việc X?"), rồi tự kiểm chứng trong std docs.

### 07 · Error handling

- **Nội dung:** `panic!` và `Result`; `unwrap`/`expect` và khi nào dùng được; toán tử `?`; các combinator của `Option`/`Result` (`map`, `and_then`, `ok_or`, `unwrap_or_else`); enum lỗi tự định nghĩa; `From` để chuyển đổi lỗi; `Box<dyn Error>`; tổng quan `thiserror` và `anyhow`.
- **Tư duy:** lỗi là giá trị nằm trong chữ ký hàm, không phải exception; bên gọi buộc phải quyết định xử lý.
- **Luyện với AI:** so sánh với `try/catch` và `if err != nil`; nhờ AI review các kiểu lỗi bạn thiết kế.

### 08 · Modules, crates & packages

- **Nội dung:** cây module; `mod`, `pub`, `use`; đường dẫn (`crate::`, `super::`, `self::`); file và thư mục; library crate và binary crate; workspace; dependency, semver và feature; visibility như một phần thiết kế API.
- **Tư duy:** module được khai báo trong code, không tự sinh ra từ cấu trúc thư mục.
- **Luyện với AI:** nhờ AI dẫn bạn đi qua cây module của một crate thật mà bạn đang dùng.

### Project P1 · `todo-cli`

Ứng dụng quản lý todo dòng lệnh: thêm, liệt kê, đánh dấu xong, xoá, độ ưu tiên, lưu ra file. Dùng struct, enum, collection, xử lý lỗi và module. Tuỳ chọn: `clap` để parse tham số, `serde` cho JSON.

## Phase 2 — Trừu tượng hoá & hệ thống kiểu (tuần 5–8)

### 09 · Generics

- **Nội dung:** hàm, struct, enum và khối `impl` generic; giới thiệu trước trait bound; monomorphization (không tốn chi phí runtime); const generics cơ bản.
- **Tư duy:** generic được compile riêng cho từng kiểu cụ thể — giống template C++ nhưng được kiểm tra kiểu ngay từ đầu, khác với type erasure của Java.
- **Luyện với AI:** tổng quát hoá một hàm ở bài 06 và yêu cầu AI giải thích từng bound nó thêm vào.

### 10 · Traits

- **Nội dung:** định nghĩa và implement trait; default method; bound và `where`; `impl Trait` ở vị trí tham số và giá trị trả về; `dyn Trait` và dyn compatibility (trước đây gọi là "object safety"); các trait phổ biến trong std (`Display`, `Debug`, `From`/`Into`, `Default`, `PartialEq`/`Eq`, `PartialOrd`/`Ord`, `Hash`, `Clone`/`Copy`); `derive`; orphan rule; nạp chồng toán tử.
- **Tư duy:** hành vi dùng chung đến từ trait, không phải kế thừa class; static hay dynamic dispatch là lựa chọn tường minh của bạn.
- **Luyện với AI:** tranh luận "interface vs trait" với AI; để AI hỏi bạn về static và dynamic dispatch.

### 11 · Lifetimes

- **Nội dung:** vì sao cần lifetime; chú thích lifetime trong hàm và struct; quy tắc elision; `'static`; những hiểu lầm phổ biến (chú thích không làm giá trị sống lâu hơn).
- **Tư duy:** lifetime mô tả quan hệ giữa các reference, và compiler kiểm tra quan hệ đó.
- **Luyện với AI:** nhờ AI giải thích từng chú thích lifetime trong code của bạn; cảnh giác khi AI thêm lifetime không cần thiết.

### 12 · Closures & iterators

- **Nội dung:** closure và cách capture biến; `Fn`, `FnMut`, `FnOnce`; `move`; trait `Iterator`; các adapter (`map`, `filter`, `enumerate`, `zip`, `take`, `skip`, `flat_map`, `fold`); `collect` và suy luận kiểu; tính lười (laziness); tự implement `Iterator`; hiệu năng vòng lặp so với iterator.
- **Tư duy:** chuỗi iterator là cách viết idiomatic và được compile ra code nhanh ngang vòng lặp viết tay.
- **Luyện với AI:** viết lại các vòng lặp cũ thành chuỗi iterator, rồi hỏi AI xem code có dễ đọc hơn không.

### 13 · Testing & documentation

- **Nội dung:** unit test và `#[cfg(test)]`; integration test; doc test; `#[should_panic]`; test trả về `Result`; tổ chức test; doc comment, rustdoc và `cargo doc`.
- **Tư duy:** test và tài liệu nằm cạnh code, và ví dụ trong tài liệu cũng được chạy như test.
- **Luyện với AI:** viết test trước, để AI đề xuất edge case còn thiếu, rồi tự quyết định case nào thực sự quan trọng.

### 14 · Smart pointers

- **Nội dung:** `Box<T>` và kiểu đệ quy; `Deref`; `Drop`; `Rc<T>`; `RefCell<T>` và interior mutability; `Weak<T>` và vòng tham chiếu; chọn loại nào khi nào.
- **Tư duy:** chia sẻ ownership và chia sẻ quyền sửa là chi phí tường minh, phải chủ động chọn.
- **Luyện với AI:** khi AI dùng ngay `Rc<RefCell<T>>`, yêu cầu nó đưa ra thiết kế chỉ dùng ownership thông thường trước.

### Project P2 · `expr-calc`

Máy tính biểu thức có REPL: tokenizer → parser → AST (`Box`) → evaluator, có biến, thông báo lỗi chỉ đúng vị trí sai. Dùng enum, trait, iterator, xử lý lỗi và smart pointer, kèm nhiều test.

## Phase 3 — Concurrency & Rust trong production (tuần 9–12)

### 15 · Concurrency

- **Nội dung:** thread và closure `move`; scoped thread; channel (`mpsc`); `Mutex` và `RwLock`; `Arc`; `Send` và `Sync`; tổng quan atomics; tổng quan `rayon`.
- **Tư duy:** data race là lỗi compile ("fearless concurrency").
- **Luyện với AI:** hỏi AI vì sao một kiểu không phải `Send`; so sánh với goroutine và thread của Java.

### 16 · Async Rust

- **Nội dung:** `Future` và `async`/`await`; vì sao cần runtime; tokio cơ bản (runtime, `spawn`, `join!`, `select!`); async I/O; async so với thread; các bẫy (blocking trong async, future không `Send`).
- **Tư duy:** future là state machine lười; không có gì chạy cho đến khi có ai đó poll nó.
- **Luyện với AI:** so sánh với promise của JS, task của C#, asyncio của Python; đối chiếu API tokio với đúng phiên bản trên docs.rs.

### 17 · Macros

- **Nội dung:** `macro_rules!` (matcher, lặp, hygiene); khi nào macro là công cụ sai; tổng quan procedural macro (derive, attribute, function-like); `cargo expand`.
- **Tư duy:** macro biến đổi cú pháp lúc compile và có hygiene — không phải thay thế văn bản như preprocessor của C.
- **Luyện với AI:** nhờ AI expand một macro bằng tay từng bước, rồi kiểm chứng bằng `cargo expand`.

### 18 · Unsafe & FFI

- **Nội dung:** `unsafe` cho phép gì (và không cho phép gì); raw pointer; xây abstraction an toàn bên trên code unsafe; gọi C qua FFI; Miri để phát hiện undefined behavior.
- **Tư duy:** `unsafe` không tắt borrow checker; nó chuyển trách nhiệm giữ các bất biến mà compiler không kiểm tra được sang bạn.
- **Luyện với AI:** coi mọi đề xuất `unsafe` từ AI là cờ đỏ và yêu cầu phương án an toàn.

### 19 · Idiomatic & performant Rust

- **Nội dung:** Rust API guidelines; pattern newtype, builder, typestate; `From`/`AsRef`/`Into` trong thiết kế API; `clippy::pedantic`; benchmark với `criterion`; profiling; tránh clone và cấp phát bộ nhớ thừa.
- **Tư duy:** zero-cost abstraction — đo đạc, đừng đoán.
- **Luyện với AI:** nhờ AI review một project bạn đã viết, rồi benchmark các đề xuất của nó.

### Project P3 · `kv-server`

Server key-value TCP bất đồng bộ trên tokio: giao thức văn bản đơn giản (`GET`/`SET`/`DEL`), nhiều client đồng thời, TTL, lưu trữ bằng append-only log, tắt máy an toàn (graceful shutdown), và integration test giao tiếp với server thật.

## Nguồn chính thức

Mỗi bài đều dẫn tới tài liệu chính thức để bạn đọc đầy đủ:

- The Rust Programming Language ("the Book"): https://doc.rust-lang.org/book/
- Rust by Example: https://doc.rust-lang.org/rust-by-example/
- Tài liệu thư viện chuẩn: https://doc.rust-lang.org/std/
- The Cargo Book: https://doc.rust-lang.org/cargo/
- Rust API Guidelines: https://rust-lang.github.io/api-guidelines/
- Tokio tutorial: https://tokio.rs/tokio/tutorial
- The Rustonomicon (unsafe): https://doc.rust-lang.org/nomicon/
