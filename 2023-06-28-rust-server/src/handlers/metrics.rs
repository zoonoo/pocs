use std::convert::Infallible;
use hyper::{ Body, Request, Response };

pub async fn metrics(_: Request<Body>) -> Result<Response<Body>, Infallible> {
    Ok::<Response<Body>, Infallible>(Response::new(Body::from("Hello World!")))
}
