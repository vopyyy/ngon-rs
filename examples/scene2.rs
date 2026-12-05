use ngon_port::matter::*;
use ngon_port::matter::{shapes, constraint};
fn main(){
    let mut e=Engine::new();
    let b=shapes::rectangle(&mut e.bodies,300.0,100.0,34.0,24.0,&BodyOptions{angle:Some(0.2),..Default::default()},None);
    e.add_body(b);
    let pin=constraint::create(&e.bodies,&ConstraintOptions{point_a:Some(V{x:300.0,y:40.0}),body_b:Some(b),point_b:Some(V{x:5.0,y:-3.0}),stiffness:Some(0.9),length:Some(0.0),..Default::default()});
    e.add_constraint(pin);
    for f in 1..=120{
        e.update(1000.0/60.0,1.0,&mut NoHandler);
        let bd=&e.bodies.v[b]; let c=&e.constraints[0];
        println!("{} {} {:?} {:?} {:?} {:?} {:?} 0 {:?} {:?} {:?}",f,bd.id,bd.position.x,bd.position.y,bd.angle,bd.velocity.x,bd.velocity.y,c.point_b.x,c.point_b.y,c.angle_b);
    }
}
