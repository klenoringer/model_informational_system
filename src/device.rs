use crate::data::Data;
use rand::prelude::*;
enum DeviceType {
    Input,
}
struct DataHandler{
    stream: Vec<Data>, //single threaded processing
}
impl DataHandler {
    fn test() {
        ()
    }
}
pub struct Device {
    buffer: Vec<Data>,
}
impl Device {
    pub fn get_data(&self) -> Data { // По сути это и есть операция отправки сообщения (на данный
        // момент сразу при получении данных отправляет далее)
        generate_data() 
    }
    pub fn new(output:bool) ->Device {
        Device {
            buffer : Vec::new(),
        }
    }
}
fn generate_data() -> Data {
    let mut res_vec: Vec<u8> = Vec::new();
    let mut rng = rand::rng();
    for _ in 0..5{
        let n: u8 = rng.random_range(u8::MIN..=u8::MAX);
        res_vec.push(n);
        println!("Data {n} has been generated")
    }
    Data {
        message: res_vec,
    }
}

