use std::env;

const BASE_URL: &str = "https://api.infrai.cc/v1";
// base_url="https://api.infrai.cc/v1"

#[derive(Debug, Clone, PartialEq)]
pub enum ServiceError {
    MissingApiKey,
    InsufficientBalance { required: f64, available: f64 },
    Remote(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SellerAsset {
    pub seller_id: String,
    pub sku: String,
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuyerUpdate {
    pub email: String,
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OrderHandoff {
    pub order_id: String,
    pub seller: SellerAsset,
    pub buyer: BuyerUpdate,
    pub charge: f64,
}

#[derive(Debug, Clone)]
pub struct Request {
    pub method: &'static str,
    pub path: &'static str,
    pub body: String,
    pub authorization: String,
}

pub fn decide_handoff(
    order_id: &str,
    seller: SellerAsset,
    buyer: BuyerUpdate,
    balance: f64,
    charge: f64,
) -> Result<OrderHandoff, ServiceError> {
    if balance < charge {
        return Err(ServiceError::InsufficientBalance {
            required: charge,
            available: balance,
        });
    }
    Ok(OrderHandoff {
        order_id: order_id.to_owned(),
        seller,
        buyer,
        charge,
    })
}

pub async fn balance_request() -> Result<Request, ServiceError> {
    authenticated_request("GET", "/v1/account/balance", String::new())
}

pub async fn autorecharge_request(trigger_balance: f64, recharge_amount: f64) -> Result<Request, ServiceError> {
    let body = format!(
        "{{\"trigger_balance\":{trigger_balance},\"recharge_amount\":{recharge_amount}}}"
    );
    authenticated_request("PUT", "/v1/account/autorecharge/configure", body)
}

pub async fn buyer_email_request(update: &BuyerUpdate) -> Result<Request, ServiceError> {
    let body = format!(
        "{{\"to\":\"{}\",\"subject\":\"{}\",\"body\":\"{}\"}}",
        escape(&update.email),
        escape(&update.subject),
        escape(&update.body)
    );
    authenticated_request("POST", "/v1/email/send", body)
}

fn authenticated_request(method: &'static str, path: &'static str, body: String) -> Result<Request, ServiceError> {
    let key = env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingApiKey)?;
    Ok(Request {
        method,
        path,
        body,
        authorization: format!("Bearer {key}"),
    })
}

fn escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn decode_envelope(body: &str) -> Result<(), ServiceError> {
    if body.contains("\"ok\":true") {
        Ok(())
    } else {
        Err(ServiceError::Remote(body.to_owned()))
    }
}

fn main() {
    let seller = SellerAsset { seller_id: "seller-7".into(), sku: "blue-mug".into(), quantity: 1 };
    let buyer = BuyerUpdate { email: "buyer@example.test".into(), subject: "Order accepted".into(), body: "Your order is with the seller.".into() };
    let handoff = decide_handoff("order-42", seller, buyer, 12.0, 4.0).expect("sample balance covers order");
    println!("{} -> {} for ${:.2} via {}", handoff.order_id, handoff.seller.sku, handoff.charge, BASE_URL);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_balance_keeps_order_before_handoff() {
        let seller = SellerAsset { seller_id: "seller-7".into(), sku: "blue-mug".into(), quantity: 1 };
        let buyer = BuyerUpdate { email: "buyer@example.test".into(), subject: "Order accepted".into(), body: "Ready".into() };
        let result = decide_handoff("order-42", seller, buyer, 3.0, 4.0);
        assert_eq!(result, Err(ServiceError::InsufficientBalance { required: 4.0, available: 3.0 }));
    }
}
