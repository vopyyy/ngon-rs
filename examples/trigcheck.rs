use ngon_port::matter::fmath;
fn main(){
    let t=std::fs::read_to_string("/tmp/trig/ref.txt").unwrap();
    let mut cnt=[[0u32;4];5]; let mut tot=[0u32;5];
    for (i,l) in t.lines().enumerate(){
        let p:Vec<u64>=l.split(' ').map(|h|u64::from_str_radix(h,16).unwrap()).collect();
        let x=f64::from_bits(p[0]); let k=i%5; tot[k]+=1;
        if fmath::cos(x).to_bits()!=p[1]{cnt[k][0]+=1}
        if fmath::sin(x).to_bits()!=p[2]{cnt[k][1]+=1}
        // atan2 ref used a second random we can't recover; only compare pow on |x|+0.5
        if fmath::pow(x.abs()+0.5,0.32).to_bits()!=p[4]{cnt[k][3]+=1}
    }
    for k in 0..5{println!("class {} (n {}): cos {} sin {} pow {}",k,tot[k],cnt[k][0],cnt[k][1],cnt[k][3]);}
}
