use crate::{Order, STATUSES, dom::*, totals, update, visible};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static ORDERS: RefCell<Vec<Order>> = RefCell::new(load("orders", Vec::new()));
}

fn row(o: &Order) -> String {
    let done = if o.open() { "" } else { "done" };
    let note = if o.note.is_empty() {
        String::new()
    } else {
        format!(" · {}", escape(&o.note))
    };
    let options: String = STATUSES
        .iter()
        .map(|s| {
            let selected = if o.status == *s { " selected" } else { "" };
            format!("<option{selected}>{s}</option>")
        })
        .collect();
    let id = o.id;
    format!(
        r#"<li class="list-item {done}" style="flex-wrap:wrap">
        <div style="flex:1;min-width:180px"><b>{}</b> · {}<div class="muted">{}{note} · {}</div></div>
        <div class="row" style="gap:6px"><select data-id="{id}" class="st" aria-label="Trạng thái" style="width:auto;padding:6px 8px;font-size:13px">{options}</select>
        <button class="btn sm danger" aria-label="Xóa đơn" data-del="{id}">✕</button></div></li>"#,
        escape(&o.customer),
        escape(&o.item),
        vnd(o.price),
        escape(&o.date)
    )
}

fn render() {
    ORDERS.with_borrow(|orders| {
        let (open, revenue) = totals(orders);
        text("s-count", orders.len().to_string());
        text("s-open", open.to_string());
        text("s-rev", vnd(revenue));
        let view = visible(orders, &value("filter"));
        if view.is_empty() {
            let message = if orders.is_empty() {
                "Chưa có đơn nào — thêm đơn đầu tiên ở trên nhé!"
            } else {
                "Không có đơn nào ở trạng thái này."
            };
            html("list", format!(r#"<div class="empty">{message}</div>"#));
        } else {
            let rows: String = view.into_iter().map(row).collect();
            html("list", format!(r#"<ul class="list">{rows}</ul>"#));
        }
    });
}

#[wasm_bindgen(start)]
pub fn start() {
    on("btn-add", "click", |_| {
        let customer = value("customer").trim().to_owned();
        if customer.is_empty() {
            toast("Nhập tên khách trước đã");
            return;
        }
        let mut item = value("item").trim().to_owned();
        if item.is_empty() {
            item = "Sản phẩm".to_owned();
        }
        let date =
            String::from(js_sys::Date::new_0().to_locale_date_string("vi-VN", &JsValue::UNDEFINED));
        ORDERS.with_borrow_mut(|orders| {
            let id = new_id(orders.iter().map(|o| o.id));
            orders.push(Order {
                id,
                customer,
                item,
                price: num("price").max(0.),
                note: value("note").trim().to_owned(),
                status: "Mới".to_owned(),
                date,
            });
            save("orders", orders);
        });
        for id in ["customer", "item", "note"] {
            set_value(id, "");
        }
        set_value("price", "0");
        render();
        toast("Đã thêm đơn");
    });
    on("filter", "change", |_| render());
    on("list", "change", |event| {
        let Some(field) = closest(&event, "select[data-id]") else {
            return;
        };
        let Some(id) = field
            .get_attribute("data-id")
            .and_then(|s| s.parse::<u64>().ok())
        else {
            return;
        };
        let status = field_value(&field);
        let changed = ORDERS.with_borrow_mut(|orders| {
            if !update(orders, id, &status) {
                return false;
            }
            save("orders", orders);
            true
        });
        if changed {
            render();
            toast(format!("Đã cập nhật: {status}"));
        }
    });
    on("list", "click", |event| {
        let Some(id) = data(&event, "del").and_then(|s| s.parse::<u64>().ok()) else {
            return;
        };
        ORDERS.with_borrow_mut(|orders| {
            orders.retain(|o| o.id != id);
            save("orders", orders);
        });
        render();
        toast("Đã xóa đơn");
    });
    render();
}
