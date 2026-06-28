use rand::{ RngExt};

const RESET: &str = "\x1b[0m";
const VERDE: &str = "\x1b[32m";
const ROJO: &str = "\x1b[31m";

#[derive(Copy, Clone)]
struct Celula{
    estado: bool
}
#[derive(Copy, Clone)]

struct  Mundo{
    tablero: [[Celula;20];20],
    dia: u32
}
impl Celula {
    fn set_estado(&mut self, estado: bool) {
        self.estado = estado;
    }
    
}

impl Mundo {
    fn new() -> Self {
        Self { 
            tablero: [[Celula { estado: false }; 20]; 20],
            dia: 1
        }
    }
}

fn show_mundo(mundo:Mundo){
    let tablero = mundo.tablero;
    for i in 0..tablero.len(){
        for j in 0..tablero[i].len(){
            if j == 0 {
                print!("\n")
            }
            let celula = tablero[i][j];
            draw_square(celula.estado);
        }
    }
}

fn draw_square(estado: bool) {
    if estado {
        print!("{}■  {}", VERDE, RESET);
    } else {
        print!("{}■  {}", ROJO, RESET);

    }
}

fn random_bool() -> bool {
    let mut rng = rand::rng(); // thread_rng está en rand, no en rand::Rng
    rng.random() // o rng.r#gen() si da error
}


fn simulacion_inicial(mundo: &mut Mundo){
    for i in 0..mundo.tablero.len(){
        for j in 0..mundo.tablero[i].len(){
            mundo.tablero[i][j].set_estado(random_bool());    
        }
    }
}

fn main(){
    let mut mundo: Mundo = Mundo::new();
    println!("Bienvenido al juego de la vida");
    print!("Este es su tablero inicial:");
    simulacion_inicial(&mut mundo);
    show_mundo(mundo);
    let mut historial:Vec<Mundo>= Vec::new();
    historial.push(mundo);
}