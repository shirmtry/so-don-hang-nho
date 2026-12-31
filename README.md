# 📋 Sổ Đơn Hàng Nhỏ
**Đơn nào mới, đơn nào đang gửi, đơn nào xong? Cập nhật một chạm, khỏi quên khách.**

_Sổ theo dõi đơn hàng cho shop nhỏ, lưu ngay trong trình duyệt của bạn._

![Rust](https://img.shields.io/badge/Rust-WebAssembly-1d4e3e?style=for-the-badge&logo=rust)
![Privacy](https://img.shields.io/badge/Privacy-100%25%20Client--Side-1d4e3e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge)

## 💡 Tại sao lại làm tool này?

Nhiều đơn cùng lúc, nhắn tin trôi hết là **quên ai chưa gửi hàng**. Một danh sách gọn gàng giúp bạn nắm tình hình trong vài giây.

Không cần phần mềm quản lý bán hàng, không mất phí.

## ✨ Tính năng nổi bật

* ➕ **Thêm đơn nhanh**: Tên khách, sản phẩm, số tiền và trạng thái.
* 🔄 **Đổi trạng thái một chạm**: Mới → Đang đóng → Đã gửi → Đã nhận, hoặc Đã hủy.
* 🔎 **Lọc theo trạng thái**: Xem riêng các đơn mới hoặc đơn đang gửi.
* 💰 **Thống kê doanh thu**: Tổng số đơn và tổng tiền của các đơn chưa hủy.
* 🔒 **Riêng tư 100%**: Mọi thứ xử lý ngay trên máy bạn. Không có server, không lưu dữ liệu của bạn đi đâu cả.

## 🚀 Chạy nhanh trên máy

Cài Rust stable bằng rustup. Chạy hai lệnh sau một lần để cài đích WebAssembly và Trunk.

```shell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

```shell
git clone https://github.com/shirmtry/so-don-hang-nho.git
cd so-don-hang-nho
cargo test --locked
trunk serve
```

Mở http://localhost:5173. Trunk biên dịch Rust thành WebAssembly và tạo mã nạp mô-đun cho trình duyệt.

```shell
trunk build --release
```

Đưa nguyên thư mục `dist/` lên máy chủ tĩnh. Máy chủ cần trả về `application/wasm` cho tệp `.wasm`. Đường dẫn tài nguyên tương đối cho phép đặt ứng dụng trong thư mục con. Có thể dùng các lệnh npm cũ sau khi cài Trunk.

Dữ liệu cũ trong localStorage được đọc lại khi bạn dùng cùng trình duyệt, giao thức, tên miền và cổng.

## 🎮 Cách dùng

1. Nhập tên khách, sản phẩm và số tiền.
2. Bấm Thêm đơn.
3. Dùng nút trạng thái trên từng đơn để cập nhật tình hình giao hàng.
4. Lọc theo trạng thái hoặc xóa đơn không cần nữa.

## ☕ Donate / Ủng hộ tác giả

Nếu thấy tool giúp bạn tiết kiệm thời gian, mời tác giả ly cà phê nha **hẹ hẹ**!

| Ngân hàng | Số tài khoản |
| --- | --- |
| **MB Bank** | `0374756847` |

Made with ❤️ & Rust · **Sổ Đơn Hàng Nhỏ**
