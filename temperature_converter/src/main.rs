fn main() {
    let temperature: f64 = 30.0;
    let result: f64 = celcius_to_fahrenheit(temperature);
    println!("{temperature}°C = {result:.1}°F");

    let result: f64 = fahrenheit_to_celcius(result);
    println!("Kembali ke Celsius: {result:.1}°C")
}

fn celcius_to_fahrenheit(celcius: f64) -> f64 {
    (celcius * 9.0 / 5.0) + 32.0
}

fn fahrenheit_to_celcius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}
