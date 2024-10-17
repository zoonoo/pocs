pub trait PaymentService {
    fn charge_customer(customer_id: u32, amount: f64) -> Result<(), &'static str>;
    fn refund_customer(customer_id: u32, amount: f64) -> Result<(), &'static str>;
}

pub struct PaymentServiceImpl;

impl PaymentService for PaymentServiceImpl {
    fn charge_customer(customer_id: u32, amount: f64) -> Result<(), &'static str> {
        // Logic to charge the customer
        Ok(())
    }

    fn refund_customer(customer_id: u32, amount: f64) -> Result<(), &'static str> {
        // Logic to refund the customer (compensation transaction)
        Ok(())
    }
}
