use std::time::{Duration, Instant};

use zedx::{
    can::{error::CanError, socketcan::CanBus},
    pids::mode01::{
        Pid, pid_0a::FuelPressure, pid_0c::EngineSpeed, pid_0d::VehicleSpeed,
        pid_0e::TimingAdvance, pid_0f::IntakeAirTemperature, pid_05::EngineCoolantTemperature,
    },
};

fn show<P: Pid>(bus: &CanBus) {
    let start = Instant::now();
    let result = bus.query::<P>();
    let elapsed = start.elapsed();

    match result {
        Ok(v) => println!(
            "{:<45} {:?} {}  ({:?})",
            P::NAME,
            v,
            P::UNIT.unwrap_or(""),
            elapsed
        ),
        Err(e) => eprintln!("{:<45} error: {:?}  ({:?})", P::NAME, e, elapsed),
    }
}

fn main() -> Result<(), CanError> {
    let bus = CanBus::open("vcan0", Duration::from_millis(100))?;

    loop {
        show::<EngineSpeed>(&bus);
        show::<VehicleSpeed>(&bus);
        show::<EngineCoolantTemperature>(&bus);
        show::<IntakeAirTemperature>(&bus);
        show::<TimingAdvance>(&bus);
        show::<FuelPressure>(&bus);
        println!("---");
        std::thread::sleep(Duration::from_millis(500));
    }
}
