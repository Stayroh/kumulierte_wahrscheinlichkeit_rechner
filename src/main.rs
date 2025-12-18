use std::io::{self, Read};

trait ReadNumberInput: Sized {
    fn read_input() -> Option<Self>;
}

impl ReadNumberInput for i32 {
    fn read_input() -> Option<Self> {
        let mut input_string = String::new();
        io::stdin().read_line(&mut input_string).ok()?;
        input_string.trim().parse::<i32>().ok()
    }
}


impl ReadNumberInput for f32 {
    fn read_input() -> Option<Self> {
        let mut input_string = String::new();
        io::stdin().read_line(&mut input_string).ok()?;
        input_string.trim().parse::<f32>().ok()
    }
}

fn read_input_retry<T>() -> T
where
    T: ReadNumberInput,
{
    let mut result: Option<T> = None;
    while result.is_none() {
        result = T::read_input();
        if result.is_none() {
            println!("Ungültige Eingabe. Bitte eine Zahl eingeben:");
        }
    }
    result.unwrap()
}





fn binomial_koeffizient(n: u32, k: u32) -> f64 {
    let mut result = 1.0;
    let k = k.min(n - k); // use symmetry
    for i in 0..k {
        result *= (n - i) as f64;
        result /= (i + 1) as f64;
    }
    result
}

fn binomial_verteilung(k: i32, n: i32, p: f64) -> f64 {
    binomial_koeffizient(n as u32, k as u32) as f64 * p.powi(k) * (1.0 - p).powi(n - k)
}
fn kumulierte_wahrscheinlichkeit(k: i32, n: i32, p: f64) -> f64 {
    if k < 0 { 0.0 } else { binomial_verteilung(k, n, p) + kumulierte_wahrscheinlichkeit(k - 1, n, p)}
}


fn main() {
    println!("Kumulierte Wahrscheinlichkeit berechnen...");
    println!("P(X ≤ k); n, p, k benötigt...");
    println!("Bitte n (Anzahl der Versuche) eingeben:");
    let n: i32 = read_input_retry();
    println!("n = {}", n);
    println!("Bitte p (Erfolgswahrscheinlichkeit) eingeben:");
    let p: f32 = read_input_retry();
    println!("p = {}", p);
    println!("Bitte k (Anzahl der Erfolge) eingeben:");
    let k: i32 = read_input_retry();
    println!("k = {}", k);
    let kumulierte_wahrscheinlichkeit = kumulierte_wahrscheinlichkeit(k, n, p as f64);
    println!("Die kumulierte Wahrscheinlichkeit P(X ≤ {}) beträgt: {:.5}", k, kumulierte_wahrscheinlichkeit);
    println!("Gegenwahrscheinlichkeit: {:.5}", 1.0 - kumulierte_wahrscheinlichkeit);
}
