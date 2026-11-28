# Học Rust cùng AI

[English](learning-with-ai.md) | [Tiếng Việt](learning-with-ai_vi.md)

AI có thể giúp bạn học Rust nhanh hơn rất nhiều — hoặc giúp bạn làm xong mọi bài tập mà chẳng học được gì. Khác biệt nằm ở cách dùng. Trang này mô tả phương pháp mà cả khoá học được xây dựng quanh nó.

## Ba vai trò

- **Compiler là trọng tài.** Compile được và test pass thì code chạy đúng. Không thì không — bất kể ai nói gì, kể cả AI.
- **AI là gia sư.** AI giải thích, đặt câu hỏi, gợi ý và review. AI không làm bài tập thay bạn.
- **Bạn là người viết code.** Đừng bao giờ commit đoạn code mà bạn không giải thích được từng dòng.

## Năm nguyên tắc

1. **Tự thử trước.** Đọc, đoán, làm thử. Chỉ hỏi AI sau khi đã thực sự cố gắng — quy ước chung: sau ~15 phút bí ở cùng một chỗ.
2. **Hỏi để hiểu, đừng hỏi để lấy đáp án.** "Vì sao giá trị này bị move ở đây?" dạy bạn nhiều hơn "sửa giúp tôi".
3. **Kiểm chứng mọi thứ.** AI sai về Rust một cách tự tin thường xuyên hơn bạn nghĩ: edition cũ, method không tồn tại, API của crate từ ba phiên bản trước. Kiểm tra bằng compiler, test, `cargo doc --open`, docs.rs, hoặc chạy thử trong sandbox của bạn (`sandbox/scratch`).
4. **Giảng lại.** Khi đã hiểu, hãy giải thích lại cho AI bằng lời của bạn và yêu cầu nó chỉ ra chỗ hổng.
5. **Làm lại không cần trợ giúp.** Nếu bạn cần tới gợi ý mức 4 hoặc 5, hôm sau hãy xoá lời giải và viết lại từ trí nhớ.

## Vòng lặp học tập

Với mỗi bài:

1. **Đọc** README. Với mỗi câu "Check yourself", ghi lại dự đoán của bạn trước khi mở đáp án.
2. **Chạy và phá các ví dụ** bằng `cargo run --example <name>`. Sửa thử, đọc lỗi, dùng `/explain` cho lỗi bạn chưa hiểu.
3. **Làm bài tập** với `cargo test exNN`. Bí? Leo thang gợi ý bên dưới, từng nấc một.
4. **Nhờ review.** Test xanh và `cargo clippy` sạch → `/review`. Sau đó so sánh với `solutions/`.
5. **Tự kiểm tra.** `/quiz` hỏi bạn 5 câu mới, từng câu một.
6. **Đánh dấu checklist** cuối bài, một cách trung thực. Mục nào chưa tick: đọc lại, hoặc nhờ AI luyện riêng phần đó.
7. **Ghi chép.** Ba dòng vào `NOTES.md`: điều gì làm tôi rối, điều gì đã thông, gặp những mã lỗi nào.

## Thang gợi ý (hint ladder)

Xin nấc thấp nhất đủ để bạn đi tiếp. `/hint` làm việc này cho bạn.

| Mức | Bạn nhận được |
| --- | --- |
| 1 | Một câu hỏi định hướng |
| 2 | Tên khái niệm hoặc API trong std |
| 3 | Một ví dụ tương tự cho bài toán khác |
| 4 | Chỉ đúng dòng sai và sai ở đâu |
| 5 | Lời giải (rồi ngày mai viết lại từ trí nhớ) |

Ví dụ với một bài tập về ownership:

1. "Chuyện gì xảy ra với `name` sau khi bạn push nó vào Vec?"
2. "Hãy tìm hiểu khác biệt giữa move và borrow (`&`)."
3. Một đoạn code 5 dòng borrow một `String` thay vì move nó, cho một bài toán khác.
4. "Dòng 12 move `name` vào Vec; dòng 14 lại dùng nó."
5. Hàm đã sửa.

Phần lớn việc học diễn ra ở mức 1 và 2. Nhảy thẳng lên mức 5 nghĩa là bỏ qua bài học.

## Thiết lập công cụ AI

### Claude Code

Chạy `claude` ở thư mục gốc của repo. `CLAUDE.md` import `AGENTS.md`, nên Claude tự động vào tutor mode. Các lệnh:

| Lệnh | Khi nào |
| --- | --- |
| `/hint 01 ex05` | bí ở một bài tập |
| `/explain E0382` | lỗi hoặc khái niệm chưa hiểu |
| `/review 01` | test đã pass |
| `/quiz 01` | cuối bài học |

### Các coding agent khác

Cursor, GitHub Copilot, Codex, Gemini CLI và hầu hết các agent khác đều đọc `AGENTS.md` ở thư mục gốc, nên cũng nhận cùng bộ quy tắc gia sư. Nếu công cụ của bạn không đọc, hãy dán prompt **Thiết lập gia sư** trong [thư viện prompt](prompt-library_vi.md) vào đầu mỗi cuộc trò chuyện. Mỗi lệnh ở trên đều có prompt tương đương trong thư viện.

### Chat assistant

Với Claude.ai, ChatGPT, Gemini hoặc tương tự, hãy mở đầu mỗi phiên bằng prompt **Thiết lập gia sư** trong [thư viện prompt](prompt-library_vi.md), rồi dùng các prompt khác khi cần.

### Tắt autocomplete inline khi làm bài tập

Tính năng gợi ý code dạng chữ mờ (Copilot, Cursor Tab...) sẽ gõ lời giải trước khi bạn kịp suy nghĩ. Hãy tắt nó cho Rust khi làm bài tập; bật lại khi làm project nếu muốn. Với VS Code và Copilot, trong user settings:

```json
"github.copilot.enable": {
  "rust": false
}
```

Giữ rust-analyzer bật: kiểu được suy luận, lỗi hiện ngay trong editor và tài liệu khi hover là kiểu trợ giúp tốt.

## Những cái bẫy AI riêng của Rust

Để ý những điều sau trong câu trả lời của AI và phản biện lại:

- **`.clone()` để borrow checker im lặng.** Đôi khi đúng, nhưng thường là dấu hiệu thiết kế có vấn đề. Hỏi: "Có làm được bằng borrow không? Clone ở đây tốn gì?"
- **`.unwrap()` khắp nơi.** Chấp nhận được trong test và prototype. Trong code thật, hãy yêu cầu xử lý lỗi đúng cách (bài 07).
- **`Rc<RefCell<T>>` là đáp án cho mọi vấn đề ownership.** Yêu cầu một thiết kế chỉ dùng ownership thông thường trước.
- **Thêm lifetime cho đến khi compile được.** Yêu cầu AI giải thích từng chú thích.
- **`unsafe` để lỗi biến mất.** Gần như luôn sai khi bạn đang học.
- **Code lỗi thời.** `extern crate`, `try!`, `#[macro_use]`, idiom của edition cũ, API cũ của tokio/clap/axum. Kiểm tra `edition` trong `Cargo.toml` và phiên bản crate trên docs.rs.
- **API bịa ra.** Method trông rất hợp lý nhưng không tồn tại. `cargo check` phân xử trong vài giây.
- **Dùng `as` để sửa lỗi lệch kiểu.** `as` cắt bớt dữ liệu mà không báo; hãy hỏi `From` hoặc `TryFrom` có phù hợp hơn không.

## Sổ ghi chép của bạn

Giữ một file `NOTES.md`: trong bản fork nếu muốn lưu lên GitHub, hoặc trong `sandbox/` nếu muốn giữ riêng. Ví dụ:

```markdown
## 2026-11-28 · Bài 02
- Rối: vì sao `let b = a;` làm `a` mất hiệu lực với String nhưng không với i32
- Đã thông: kiểu Copy được nhân bản, mọi kiểu khác bị move
- Lỗi gặp: E0382 (borrow of moved value)
```

Mỗi tuần một lần, đưa ghi chép cho AI và nhờ nó hỏi lại bạn về những chỗ từng rối. Cách này hiệu quả hơn đọc lại.
