use std::collections::VecDeque;

// --- 1. ГЕНЕРАТОР СЛУЧАЙНЫХ ЧИСЕЛ (ПРОСТОЙ LCG) ---
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Rng { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.state
    }

    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn expovariate(&mut self, lambda: f64) -> f64 {
        let u = self.next_f64();
        -(1.0 - u).ln() / lambda
    }

    fn uniform(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next_f64()
    }

    fn normal(&mut self, mean: f64, std_dev: f64) -> f64 {
        let u1 = self.next_f64();
        let u2 = self.next_f64();
        let z0 = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
        // Защита от отрицательного времени (в нормальном распределении оно может выпасть)
        let val = mean + std_dev * z0;
        if val < 0.1 { 0.1 } else { val }
    }
}

// --- 2. СТРУКТУРЫ ДАННЫХ ---
#[derive(Debug)]
struct Message {
    id: u32,
    arrival_time: f64,
}

#[derive(Debug)]
struct Broker {
    queue: VecDeque<Message>,
    busy_channels: usize,
    max_channels: usize,
}

impl Broker {
    fn new(max_channels: usize) -> Self {
        Broker {
            queue: VecDeque::new(),
            busy_channels: 0,
            max_channels,
        }
    }
}

// --- 3. СБОРЩИК СТАТИСТИКИ ---
struct Statistics {
    delays: Vec<f64>,
}

impl Statistics {
    fn new() -> Self {
        Statistics { delays: Vec::new() }
    }

    fn add_delay(&mut self, delay: f64) {
        self.delays.push(delay);
    }

    fn print_report(&self, dist_name: &str) {
        if self.delays.is_empty() {
            println!("Нет данных для статистики.");
            return;
        }

        let mut sorted_delays = self.delays.clone();
        sorted_delays.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let n = sorted_delays.len();
        let mean = sorted_delays.iter().sum::<f64>() / n as f64;

        // Стандартное отклонение и коэффициент вариации
        let variance = sorted_delays.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64;
        let std_dev = variance.sqrt();
        let cv = std_dev / mean;

        // 90-й процентиль
        let p90_idx = (0.9 * n as f64).floor() as usize;
        let p90 = sorted_delays[p90_idx.min(n - 1)];

        println!("--- СТАТИСТИКА ({}) ---", dist_name.to_uppercase());
        println!("Всего обработано сообщений: {}", n);
        println!("Средняя задержка: {:.2} мс", mean);
        println!("Стандартное отклонение: {:.2} мс", std_dev);
        println!("Коэффициент вариации (CV): {:.3}", cv);
        println!("90-й процентиль задержки: {:.2} мс", p90);
        
        // Текстовая гистограмма
        println!("Гистограмма (распределение задержек):");
        let bins = 5;
        let min = sorted_delays[0];
        let max = sorted_delays[n - 1];
        let bin_width = (max - min) / bins as f64;

        for i in 0..bins {
            let lower = min + i as f64 * bin_width;
            let upper = lower + bin_width;
            let count = sorted_delays.iter().filter(|&&x| x >= lower && x < upper).count();
            let stars = "*".repeat(count / 50); // Масштаб для 5000 сообщений
            println!("[{:6.1} - {:6.1}]: {:4} {}", lower, upper, count, stars);
        }
        println!();
    }
}

// --- 4. ГЛАВНЫЙ ЦИКЛ СИМУЛЯЦИИ ---
fn run_simulation(seed: u64, num_messages: usize, dist_type: &str) -> Statistics {
    let mut rng = Rng::new(seed);
    let mut stats = Statistics::new();
    let mut broker = Broker::new(2); // 2 параллельных канала

    // Параметры (в миллисекундах)
    let arr_min = 50.0; let arr_max = 150.0;
    let srv_min = 75.0; let srv_max = 175.0;
    
    let arr_rate = 1.0 / 100.0; 
    let srv_rate = 1.0 / 125.0; 

    let arr_mean = 100.0; let arr_std = 20.0;
    let srv_mean = 125.0; let srv_std = 25.0;

    // Функции-замыкания для генерации времени
    let get_arrival = |rng: &mut Rng| match dist_type {
        "uniform" => rng.uniform(arr_min, arr_max),
        "exp"     => rng.expovariate(arr_rate),
        "normal"  => rng.normal(arr_mean, arr_std),
        _         => rng.uniform(arr_min, arr_max),
    };

    let get_service = |rng: &mut Rng| match dist_type {
        "uniform" => rng.uniform(srv_min, srv_max),
        "exp"     => rng.expovariate(srv_rate),
        "normal"  => rng.normal(srv_mean, srv_std),
        _         => rng.uniform(srv_min, srv_max),
    };

    let mut current_time = 0.0;
    let mut next_arrival = current_time + get_arrival(&mut rng);
    
    let mut departures: Vec<(f64, Message)> = Vec::new();
    let mut arrived_count = 0;
    let mut processed_count = 0;

    while processed_count < num_messages {
        let next_departure_time = departures.iter().map(|(t, _)| *t).min_by(|a, b| a.partial_cmp(b).unwrap()).unwrap_or(f64::MAX);

        if next_arrival <= next_departure_time {
            // Событие: ПРИХОД
            current_time = next_arrival;
            arrived_count += 1;
            
            let msg = Message {
                id: arrived_count,
                arrival_time: current_time,
            };

            if broker.busy_channels < broker.max_channels {
                broker.busy_channels += 1;
                let service_time = get_service(&mut rng);
                departures.push((current_time + service_time, msg));
            } else {
                broker.queue.push_back(msg);
            }
            
            next_arrival = current_time + get_arrival(&mut rng);
        } else {
            // Событие: УХОД (канал освободился)
            current_time = next_departure_time;
            
            let pos = departures.iter().position(|(t, _)| *t == next_departure_time).unwrap();
            let (_, finished_msg) = departures.remove(pos);

            let delay = current_time - finished_msg.arrival_time;
            stats.add_delay(delay);
            processed_count += 1;
            
            broker.busy_channels -= 1;

            if let Some(next_msg) = broker.queue.pop_front() {
                broker.busy_channels += 1;
                let service_time = get_service(&mut rng);
                departures.push((current_time + service_time, next_msg));
            }
        }
    }

    stats
}

fn main() {
    // Запускаем симуляцию для трех разных распределений
    let distributions = ["uniform", "exp", "normal"];

    for dist in distributions {
        let mut total_delays = Vec::new();

        // Делаем 5 прогонов с разными seed (требование препода)
        for seed in 0..5 {
            let stats = run_simulation(seed, 1000, dist);
            total_delays.extend(stats.delays);
        }

        // Собираем общую статистику
        let mut total_stats = Statistics::new();
        total_stats.delays = total_delays;

        // Выводим отчет
        total_stats.print_report(dist);
    }
    
    println!("Симуляция завершена.");
}
