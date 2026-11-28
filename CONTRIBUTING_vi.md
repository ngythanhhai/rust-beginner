# Đóng góp

[English](CONTRIBUTING.md) | [Tiếng Việt](CONTRIBUTING_vi.md)

Cảm ơn bạn đã giúp sức! Mọi đóng góp đều được hoan nghênh: sửa lỗi, bài học mới, bản dịch, bài tập hay hơn.

## Nguyên tắc

- **Đối tượng:** lập trình viên đã biết lập trình. Không giảng kiến thức lập trình cơ bản; hãy giải thích Rust khác ở đâu và vì sao.
- **Ngắn và chạy được.** Một snippet 5 dòng kèm ví dụ chạy được tốt hơn một đoạn văn dài.
- **Đã kiểm chứng.** Mọi output, mã lỗi và đáp án "có compile không?" trong bài đều đã được kiểm tra bằng cách chạy thật.
- **Đúng phạm vi.** Bài tập chỉ dùng kiến thức của bài hiện tại và các bài trước (xem [chương trình học](docs/curriculum_vi.md)).
- **Song ngữ.** Mỗi file hướng dẫn đều có bản tiếng Anh (`X.md`) và tiếng Việt (`X_vi.md`).

## Thêm một bài học

```bash
./scripts/new-lesson.sh 02 ownership "Ownership"
```

Lệnh này copy `templates/lesson/` sang `lessons/02-ownership/` (package `l02-ownership`). Workspace tự nhận package mới. Sau đó, làm theo thứ tự:

1. `solutions/exercises.rs` và `tests/exercises.rs` — đến khi `cargo test --features solution` pass.
2. `src/exercises.rs` — cùng chữ ký hàm với thân là `todo!()`, mỗi bài có doc comment nêu đề bài kèm một ví dụ cụ thể.
3. `examples/` — mỗi khái niệm một file chạy được (đổi tên `demo.rs`).
4. `README.md` theo các mục của template, rồi `README_vi.md` với cùng cấu trúc.
5. Bảng lộ trình trong `README.md` và `README_vi.md`.

Với Claude Code, bạn có thể chạy `/new-lesson 02 ownership "Ownership"`. Hãy review mọi thứ nó viết kỹ như review pull request của một người lạ.

## Quy tắc cho bài học

- Mỗi bài 4–8 bài tập, từ dễ đến khó. Tên hàm mô tả việc hàm làm; test tương ứng đặt tên `exNN_<tên hàm>`.
- `src/exercises.rs` phải compile được ngay: thân hàm là `todo!()` và có `#![allow(unused_variables)]` ở đầu file. Người học phải thấy test fail, chứ không phải lỗi compile mà họ không gây ra.
- Không dùng block ```` ```rust ```` trong doc comment của bài tập: chúng sẽ chạy như doc test và fail. Dùng inline code như `` `fizzbuzz(15) == "FizzBuzz"` ``.
- Test đặt trong `tests/exercises.rs`, để cùng một bộ test chạy được với cả bài làm lẫn lời giải.
- Mỗi bài khai báo dependency ngay trong `Cargo.toml` của nó (không dùng `workspace = true` cho dependency), để `./scripts/sandbox.sh lesson NN` copy được bài vào sandbox.
- Tự làm thử bài tập trong `sandbox/` (`./scripts/sandbox.sh lesson NN`), không bao giờ trong `lessons/`, để lời giải của bạn không lọt vào phần bài tập.
- Lời giải phải idiomatic, sạch clippy, và chỉ dùng kiến thức của bài này và các bài trước. Có thể thêm comment ngắn nhắc tới cách làm ở bài sau.
- README có đủ các mục của template, kể cả "Học cùng AI" với ít nhất một "bẫy AI".

## Quy tắc dịch

- Viết bản tiếng Anh trước. Bản tiếng Việt bám theo từng mục của bản tiếng Anh.
- Giữ thuật ngữ kỹ thuật bằng tiếng Anh (ownership, borrow, trait, lifetime, crate...) và giải thích bằng tiếng Việt ở lần xuất hiện đầu tiên nếu cần.
- Không dịch code, lệnh hay output của compiler. Comment trong snippet code thì có thể dịch.
- Link trong `X_vi.md` trỏ tới bản `_vi` của các file hướng dẫn khác.
- `AGENTS.md`, `CLAUDE.md` và `.claude/` chỉ có tiếng Anh: chúng dành cho công cụ AI đọc.

## Giấy phép của phần đóng góp

Khi đóng góp, bạn đồng ý rằng phần đóng góp của mình được cấp phép giống như repo: MIT cho code và CC BY 4.0 cho nội dung (xem mục Giấy phép trong [README](README_vi.md)).

## Trước khi mở pull request

```bash
./scripts/check.sh
```

Script chạy đúng những gì CI chạy: format, bài tập compile được, clippy và test với lời giải, và kiểm tra bản dịch.
