use saga::commerce::CommerceServiceImpl;
use twopc::add;

fn main() {
    let res = add(1, 2);
    println!("Showcasing the SAGA pattern.");
    // let payment_service = PaymentServiceImpl;
    // let res = payment_service.charge_customer(1, 1.0);
    let commerce_service = CommerceServiceImpl;
    let res = commerce_service.handle_purchase(1, 1, 1);
    println!("Result: {:?}", res);
}
