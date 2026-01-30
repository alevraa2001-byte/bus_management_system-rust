use std::io;

#[derive(Debug)]
struct Bus {
    bus_id: String,
    route: String,
    total_seats: u32,
    available_seats: u32,
}

impl Bus {
    fn display(&self) {
        println!(
            "Bus ID: {} | Route: {} | Total Seats: {} | Available Seats: {}",
            self.bus_id, self.route, self.total_seats, self.available_seats
        );
    }
}

fn read_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().to_string()
}

fn main() {
    let mut buses: Vec<Bus> = Vec::new();

    loop {
        println!("\n===== BUS MANAGEMENT SYSTEM =====");
        println!("1. Add Bus");
        println!("2. View Buses");
        println!("3. Book Seat");
        println!("4. Exit");
        println!("Choose option:");

        let choice = read_input();

        match choice.as_str() {
            "1" => {
                println!("Enter Bus ID:");
                let bus_id = read_input();

                println!("Enter Route:");
                let route = read_input();

                println!("Enter Total Seats:");
                let total_seats: u32 = read_input().parse().unwrap_or(0);

                buses.push(Bus {
                    bus_id,
                    route,
                    total_seats,
                    available_seats: total_seats,
                });

                println!("✅ Bus added successfully!");
            }

            "2" => {
                if buses.is_empty() {
                    println!("❌ No buses available.");
                } else {
                    println!("\n--- Bus List ---");
                    for bus in &buses {
                        bus.display();
                    }
                }
            }

            "3" => {
                println!("Enter Bus ID to book seat:");
                let bus_id = read_input();

                let mut found = false;

                for bus in &mut buses {
                    if bus.bus_id == bus_id {
                        found = true;
                        if bus.available_seats > 0 {
                            bus.available_seats -= 1;
                            println!("🎟️ Seat booked successfully!");
                        } else {
                            println!("❌ No seats available!");
                        }
                        break;
                    }
                }

                if !found {
                    println!("❌ Bus not found!");
                }
            }

            "4" => {
                println!("👋 Exiting... Goodbye brother!");
                break;
            }

            _ => println!("❌ Invalid choice!"),
        }
    }
}
