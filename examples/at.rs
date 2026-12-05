fn main(){ let y=-395.0576204131694f64 - (-106.79362984172886); let x=925.0625078872679f64-460.0;
 println!("{:?} {:?} {:?} {:?}", y, x, ngon_port::matter::fmath::atan2(y,x), ngon_port::matter::fmath::atan((y/x).abs())); println!("libm {:?}", libm::atan2(y,x)); }
