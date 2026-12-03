use rand::{ RngExt};
use std::{thread};
use std::time::Duration;


const RESET: &str = "\x1b[0m";
const VERDE: &str = "\x1b[32m";
const ROJO: &str = "\x1b[31m";
const VECINOS: [(i32,i32);8] = [(-1,-1),(-1,0),(-1,1),(0,-1),(0,1),(1,-1),(1,0),(1,1)];

#[derive(Copy, Clone)]
struct Celula{
    estado: bool
}
#[derive(Copy, Clone)]

struct  Mundo{
    tablero: [[Celula;20];20],
    celulas_vivas: u32,
    simulacion: u32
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
            celulas_vivas : 0,
            simulacion : 0
        }
    }
}

fn show_mundo(mundo:&Mundo){
    let tablero = mundo.tablero;
    print!("\n           SIMULACION NO. {}, CELULAS VIVAS: {}",mundo.simulacion, mundo.celulas_vivas );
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
    let mut celulas_vivas:u32=0;
    for i in 0..mundo.tablero.len(){
        for j in 0..mundo.tablero[i].len(){
            mundo.tablero[i][j].set_estado(random_bool());
            if mundo.tablero[i][j].estado{
                celulas_vivas+=1;
            } 
        }
    }
    mundo.celulas_vivas=celulas_vivas;
    mundo.simulacion=0;
}

fn show_simulacion(historial: &Vec<Mundo>){
        for i in historial{
        show_mundo(i);
    }
}

fn simular_mundo(mundo:Mundo) -> Mundo {
    let mut mundo_nuevo: Mundo = Mundo::new();
    let mut celulas_vivas: u32 = 0;
    let simulacion: u32 = mundo.simulacion + 1;
    for i in 0..mundo.tablero.len(){
        for j in 0..mundo.tablero[i].len(){
                let celula: Celula= mundo.tablero[i][j];
                let mut vecinos: Vec<Celula>= Vec::new();
                for (k,l) in VECINOS{
                    let vecinoi: i32 = i as i32 +k;
                    let vecinoj: i32 = j as i32 +l;
                    if (vecinoi >=0 && vecinoj >=0) && (vecinoi < (mundo.tablero.len()).try_into().unwrap() && vecinoj < (mundo.tablero.len()).try_into().unwrap()){
                        vecinos.push(mundo.tablero[vecinoi as usize][vecinoj as usize]);
                    }
                }
                
                let mut count: i32=0;
                for k in vecinos{
                    if k.estado{
                        count+=1;
                    }
                }
                let estado: bool =definir_estado(count, celula);
                if estado{
                    celulas_vivas+=1;
                }
                mundo_nuevo.tablero[i][j].set_estado(estado);
                mundo_nuevo.celulas_vivas=celulas_vivas;
                mundo_nuevo.simulacion=simulacion;
        }
    }
    return mundo_nuevo;
}
fn definir_estado(_vecinos_vivos:i32, celula:Celula) -> bool{
    if celula.estado{
        if _vecinos_vivos<2{
            return false;
        } else if _vecinos_vivos==2 || _vecinos_vivos==3{
            return true;
        } else if _vecinos_vivos > 3 {
            return false;
        } 
    } else {
        if _vecinos_vivos==3{
            return true;
        }        
    }
    return false;
}
fn check_loop(mundo1:Mundo, mundo2:&Mundo) -> bool{
    for i in 0..mundo1.tablero.len() {
        for j in 0..mundo1.tablero[i].len(){
            if mundo1.tablero[i][j].estado != mundo2.tablero[i][j].estado{
                return false;
            }  
        }
    }
    return  true;
}

fn main(){
    let mut mundo: Mundo = Mundo::new();
    println!("Bienvenido al juego de la vida");
    print!("Este es su tablero inicial:");
    simulacion_inicial(&mut mundo);
    let mut historial:Vec<Mundo>= Vec::new();
    historial.push(mundo);
    print!("\n");
    let mut celulas_vivas=mundo.celulas_vivas;
    while  celulas_vivas>0{
        thread::sleep(Duration::from_millis(200));
        print!("\x1b[2J\x1b[H");
        let mundo_anterior: Option<Mundo> =historial.last().copied();
        let mut mundo_nuevo: Mundo= Mundo::new();
        match mundo_anterior {
            Some(x)=> mundo_nuevo = simular_mundo(x),
            None=> print!("no existe el mundo anterior"),
        };
        historial.push(mundo_nuevo);
        show_mundo(&mundo_nuevo);
        celulas_vivas=mundo_nuevo.celulas_vivas;
        if historial.len() >= 3 {
            let mundo_menosdos = historial.get(historial.len()-3);
            match mundo_menosdos {
                Some(mundo_menosdos) => if check_loop(mundo_nuevo, mundo_menosdos){
                    break;
                },
                None => print!("No hay mundo menos dos"),
            } 
        }
    }
}