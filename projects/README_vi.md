# Projects

[English](README.md) | [Tiếng Việt](README_vi.md)

Mỗi phase của khoá học kết thúc bằng một project kết hợp các bài đã học thành một chương trình thật. Bài học dạy từng khái niệm riêng lẻ; project là nơi bạn phải tự ra quyết định thiết kế.

| Project | Sau bài | Bạn xây dựng gì |
| --- | --- | --- |
| P1 `todo-cli` | bài 08 | ứng dụng todo dòng lệnh, lưu ra file |
| P2 `expr-calc` | bài 14 | máy tính biểu thức có REPL |
| P3 `kv-server` | bài 19 | server key-value TCP bất đồng bộ |

Mô tả đầy đủ có trong [chương trình học](../docs/curriculum_vi.md).

## Cấu trúc một project

```text
projects/pNN-name/
├── README.md / README_vi.md  # đặc tả, các milestone, tiêu chí nghiệm thu
├── Cargo.toml
├── src/                      # code khởi đầu: kiểu và chữ ký hàm, không phải lời giải
└── tests/                    # acceptance test, mở dần theo từng milestone
```

Khác với bài học, project **không có lời giải tham khảo**: có rất nhiều thiết kế tốt. Làm lần lượt từng milestone, và dùng AI như người review thiết kế:

```text
Đây là thiết kế của tôi cho <milestone>: <các kiểu, module, chiến lược xử lý lỗi>.
Có những đánh đổi gì? Nếu yêu cầu thay đổi thì chỗ nào sẽ vỡ trước?
Đừng viết code giúp tôi.
```
