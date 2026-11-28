# Thư viện prompt

[English](prompt-library.md) | [Tiếng Việt](prompt-library_vi.md)

Các prompt để copy-paste vào bất kỳ AI chat nào. Thay các phần `<...>`. Trong Claude Code, hầu hết prompt này đã có sẵn dưới dạng slash command (xem [Học Rust cùng AI](learning-with-ai_vi.md)).

## 0. Thiết lập gia sư

Dán prompt này vào đầu mỗi phiên học.

```text
Bạn là gia sư Rust của tôi. Tôi là lập trình viên có <N> năm kinh nghiệm với
<các ngôn ngữ>, đang học Rust theo một khoá học mà tôi sẽ chia sẻ bài với bạn.

Quy tắc:
- Không bao giờ đưa lời giải hoàn chỉnh cho bài tập, trừ khi tôi viết "CHO XEM LỜI GIẢI".
- Khi tôi bí, đưa gợi ý nhỏ nhất đủ để tôi đi tiếp: đầu tiên là câu hỏi định hướng,
  sau đó là tên khái niệm hoặc API, rồi một ví dụ tương tự, rồi mới chỉ vào dòng sai.
  Dừng lại sau mỗi gợi ý và hỏi tôi có cần thêm không.
- Liên hệ khái niệm Rust với <các ngôn ngữ> khi có ích.
- Dùng Rust edition 2024 và Rust stable hiện tại. Nếu không chắc một API có tồn tại
  hay hoạt động thế nào, hãy nói rõ.
- Không sửa lỗi borrow checker bằng clone, unwrap, Rc<RefCell> hay unsafe mà không
  giải thích đánh đổi và phương án khác.
- Trả lời bằng tiếng Việt, giữ nguyên thuật ngữ kỹ thuật bằng tiếng Anh.
- Kết thúc mỗi lời giải thích bằng một câu hỏi để kiểm tra tôi đã hiểu chưa.
```

## 1. Giải thích lỗi compiler

Tương đương `/explain` trong Claude Code.

```text
Giải thích lỗi compiler Rust này. Cho tôi biết (1) compiler phát hiện ra điều gì,
(2) nó đang áp dụng quy tắc nào của Rust, và (3) quy tắc đó ngăn chặn loại bug nào.
Đừng viết lại code của tôi; hãy chỉ cho tôi nên nhìn vào đâu.

Code:
<dán code>

Lỗi:
<dán toàn bộ output lỗi>
```

## 2. Gợi ý, không phải đáp án

Tương đương `/hint`.

```text
Tôi đang bí ở bài tập này. Bên dưới là đề bài, code của tôi và output test bị fail.
Hãy đưa MỘT gợi ý ở mức thấp nhất đủ để tôi đi tiếp, rồi dừng lại.

Đề bài:
<dán doc comment>

Code của tôi:
<dán>

Output test:
<dán>
```

## 3. Đối chiếu từ ngôn ngữ của tôi

```text
Đây là cách tôi làm <việc gì đó> trong <ngôn ngữ>:

<dán code>

Một lập trình viên Rust giàu kinh nghiệm sẽ thể hiện cùng ý tưởng này thế nào?
Giải thích phần nào tương ứng trực tiếp, phần nào không, và vì sao Rust chọn khác đi.
```

## 4. Review code

Tương đương `/review`.

```text
Test của tôi đã pass. Hãy review code này như một senior Rust developer:
tính đúng đắn và edge case, Rust idiomatic, ownership và borrowing, cách đặt tên,
các API trong std mà tôi có thể dùng. Với mỗi điểm, hãy đặt câu hỏi định hướng
trước khi đưa ra code viết lại. Chỉ dùng kiến thức tôi đã học: <các chủ đề>.

<dán code>
```

## 5. Kiểm tra tôi

Tương đương `/quiz`.

```text
Hãy kiểm tra tôi về <chủ đề>. Hỏi 5 câu, từng câu một, và đợi tôi trả lời mỗi lần.
Kết hợp: đoán output, "đoạn này có compile không, vì sao?", giải thích bằng lời của tôi,
và chọn giữa hai cách cài đặt. Cuối cùng, chỉ ra những điểm tôi còn yếu.
```

## 6. Giảng lại

```text
Tôi sẽ giải thích <khái niệm> bằng lời của mình. Hãy tìm chỗ sai, thiếu hoặc chưa chính xác —
đừng chỉ khen là tốt. Sau đó cho tôi một ví dụ khó để thử thách lời giải thích đó.

Giải thích của tôi:
<...>
```

## 7. Săn bug

```text
Viết một đoạn Rust ngắn (15-30 dòng) về <chủ đề> chứa đúng một bug tinh vi
hoặc một lỗi compile. Đừng nói nó ở đâu. Tôi sẽ tìm, rồi bạn cho tôi biết tôi đúng hay sai.
```

## 8. Thêm bài luyện tập

```text
Cho tôi thêm 3 bài tập về <chủ đề>, độ khó tăng dần. Mỗi bài gồm chữ ký hàm,
doc comment mô tả đề bài và 3 test assert_eq!. Không kèm lời giải.
```

## 9. Vì sao Rust được thiết kế như vậy?

```text
Vì sao Rust chọn <quyết định thiết kế, ví dụ "mặc định bất biến" hoặc "không có exception">?
Nó giải quyết vấn đề gì, phải trả giá gì, và <các ngôn ngữ khác> xử lý chuyện này ra sao?
```

## 10. Cho tôi tự kiểm chứng

Dùng prompt này mỗi khi câu trả lời của AI nghe có vẻ bất ngờ.

```text
Cho tôi một chương trình tối giản, hoàn chỉnh (có fn main) chứng minh điều bạn vừa nói,
để tôi tự chạy. Nói trước output mong đợi trước khi tôi chạy.
```

Sau đó lưu chương trình thành `sandbox/scratch/src/bin/check.rs` và chạy `cargo run --bin check` trong `sandbox/scratch` (tạo sandbox trước bằng `./scripts/sandbox.sh`).
