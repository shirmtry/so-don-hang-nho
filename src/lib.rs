#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod web;

use serde::{Deserialize, Serialize};

pub const STATUSES: [&str; 5] = ["Mới", "Đang đóng", "Đã gửi", "Đã nhận", "Đã hủy"];

#[derive(Debug, Deserialize, Serialize)]
pub struct Order {
    pub id: u64,
    pub customer: String,
    pub item: String,
    pub price: f64,
    #[serde(default)]
    pub note: String,
    pub status: String,
    pub date: String,
}

impl Order {
    pub fn open(&self) -> bool {
        matches!(self.status.as_str(), "Mới" | "Đang đóng" | "Đã gửi")
    }
}

/// The filter changes the visible list only, never the shop-wide totals.
pub fn totals(orders: &[Order]) -> (usize, f64) {
    let open = orders.iter().filter(|o| o.open()).count();
    let revenue = orders
        .iter()
        .filter(|o| o.status != "Đã hủy")
        .map(|o| o.price)
        .sum();
    (open, revenue)
}

pub fn visible<'a>(orders: &'a [Order], filter: &str) -> Vec<&'a Order> {
    orders
        .iter()
        .rev()
        .filter(|o| filter == "all" || o.status == filter)
        .collect()
}

pub fn update(orders: &mut [Order], id: u64, status: &str) -> bool {
    if !STATUSES.contains(&status) {
        return false;
    }
    if let Some(order) = orders.iter_mut().find(|o| o.id == id) {
        order.status = status.to_owned();
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vec<Order> {
        serde_json::from_str(r#"[
            {"id":1,"customer":"Lan","item":"Trà","price":50000,"status":"Mới","date":"1/1/2026"},
            {"id":2,"customer":"Nga","item":"Bánh","price":20000,"status":"Đã nhận","date":"1/1/2026","note":"Xong"}
        ]"#).unwrap()
    }
    #[test]
    fn fulfilled_orders_contribute_to_revenue_only() {
        let mut orders = sample();
        assert_eq!(totals(&orders), (1, 70_000.));
        assert!(update(&mut orders, 1, "Đã gửi"));
        assert_eq!(totals(&orders), (1, 70_000.));
        assert!(update(&mut orders, 1, "Đã hủy"));
        assert_eq!(totals(&orders), (0, 20_000.));
    }
    #[test]
    fn filters_without_reordering_history() {
        let orders = sample();
        assert_eq!(visible(&orders, "all")[0].id, 2);
        assert_eq!(visible(&orders, "Mới")[0].id, 1);
        assert!(visible(&orders, "Đã gửi").is_empty());
    }
    #[test]
    fn rejects_unknown_status_or_id() {
        let mut orders = sample();
        assert!(!update(&mut orders, 1, "other"));
        assert!(!update(&mut orders, 3, "Đã hủy"));
        assert_eq!(totals(&orders), (1, 70_000.));
    }
}
