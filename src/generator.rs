use rand::Rng;

pub fn gen_ran() -> u8 {
    let mut rng = rand::rng();
    let n = rng.random();
    n
}
