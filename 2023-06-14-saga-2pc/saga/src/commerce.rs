use crate::inventory::InventoryServiceImpl;
use crate::payment::PaymentServiceImpl;

pub trait CommerceService {
    fn handle_purchase(customer_id: u32, item_id: u32, quantity: u32) -> Result<(), ()>;
}

pub struct CommerceServiceImpl;

const payment_service: PaymentServiceImpl = PaymentServiceImpl;
const inventory_service: InventoryServiceImpl = InventoryServiceImpl;

impl CommerceService for CommerceServiceImpl {
    fn handle_purchase(customer_id: u32, item_id: u32, quantity: u32) -> Result<(), ()> {
        let inventory_result = inventory_service.decrease_stock(item_id, quantity);
        if inventory_result.is_err() {
            return Err(());
        }
        let amount: f64 = 1.0;
        let payment_result = payment_service.charge_customer(customer_id, amount);
        if payment_result.is_err() {
            let _ = inventory_service.increase_stock(item_id, quantity); // Compensation transaction
            return Err(());
        }
        Ok(())
    }
}
