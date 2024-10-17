pub trait InventoryService {
    fn decrease_stock(&self, item_id: u32, quantity: u32) -> Result<(), &'static str>;
    fn increase_stock(&self, item_id: u32, quantity: u32) -> Result<(), &'static str>;
}

pub struct InventoryServiceImpl;

impl InventoryService for InventoryServiceImpl {
    fn decrease_stock(&self, item_id: u32, quantity: u32) -> Result<(), &'static str> {
        // Logic to decrease the stock
        Ok(())
    }

    fn increase_stock(&self, item_id: u32, quantity: u32) -> Result<(), &'static str> {
        // Logic to increase the stock (compensation transaction)
        Ok(())
    }
}
