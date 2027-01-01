//! cargo run --release --features serde --example serde_bench
use std::time::Instant;
#[derive(svid::Svid, Copy, Clone, PartialEq, Eq, Debug)]
#[svid(registry = Reg)]
#[repr(u8)]
pub enum SvidTag {
    UserId = 1,
    GroupId = 2,
}
#[derive(svid::SvidDomain, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[svid(error_label = "principal")]
pub enum Principal {
    User(UserId),
    Group(GroupId),
}
#[derive(svid::Svid, Copy, Clone, PartialEq, Eq, Debug)]
#[svid(registry = Reg128, bits = 128)]
#[repr(u16)]
pub enum Tags128 {
    DocId = 256,
    FileId = 257,
}
#[derive(serde::Deserialize)]
struct Poly {
    #[serde(with = "svid::serde_i64")]
    #[allow(dead_code)]
    id: i64,
}

fn time<T>(name: &str, n: usize, mut f: impl FnMut() -> T) {
    let mut best = f64::MAX;
    for _ in 0..15 {
        let t = Instant::now();
        std::hint::black_box(f());
        best = best.min(t.elapsed().as_nanos() as f64 / n as f64);
    }
    println!("{name:<40} {best:>7.2} ns/id (best of 15)");
}
fn main() {
    let reg = Reg::new(false);
    let n = 100_000;
    let users: Vec<UserId> = (0..n).map(|_| reg.user_id.generate_id()).collect();
    let json = serde_json::to_string(&users).unwrap();
    let principals: Vec<Principal> = users.iter().map(|u| Principal::User(*u)).collect();
    let pjson = serde_json::to_string(&principals).unwrap();
    let polys = format!(
        "[{}]",
        users
            .iter()
            .map(|u| format!("{{\"id\":\"{}\"}}", u.to_str()))
            .collect::<Vec<_>>()
            .join(",")
    );
    time("serde_json::from_str Vec<UserId>", n, || {
        serde_json::from_str::<Vec<UserId>>(&json).unwrap()
    });
    time("serde_json::from_str Vec<Principal>", n, || {
        serde_json::from_str::<Vec<Principal>>(&pjson).unwrap()
    });
    let reg128 = Reg128::new(false);
    let docs: Vec<DocId> = (0..n).map(|_| reg128.doc_id.generate_id()).collect();
    let djson = serde_json::to_string(&docs).unwrap();
    time("serde_json::from_str Vec<DocId> (SVID128)", n, || {
        serde_json::from_str::<Vec<DocId>>(&djson).unwrap()
    });
    let raw: Vec<svid::Svid128> = docs.iter().map(|d| d.to_raw()).collect();
    let rjson = serde_json::to_string(&raw).unwrap();
    time("serde_json::from_str Vec<Svid128> (raw)", n, || {
        serde_json::from_str::<Vec<svid::Svid128>>(&rjson).unwrap()
    });
    time("serde_json::from_str serde_i64 field", n, || {
        serde_json::from_str::<Vec<Poly>>(&polys).unwrap()
    });
}
