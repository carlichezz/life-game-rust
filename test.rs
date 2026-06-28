const RESET: &str = "\x1b[0m";
const VERDE: &str = "\x1b[32m";
const ROJO: &str = "\x1b[31m";

fn main() {
    // Cuadrado verde
    print!("{}■{} ", VERDE, RESET);
    // Cuadrado rojo  
    print!("{}■{}", ROJO, RESET);
    // Salto de línea
    println!("\n");
}