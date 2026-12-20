use std::time::{Duration, Instant};

use zedx::{
    can::{error::CanError, socketcan::CanBus},
    pids::{
        mode01::{
            Pid, pid_0a::FuelPressure, pid_0c::EngineSpeed, pid_0d::VehicleSpeed,
            pid_0e::TimingAdvance, pid_0f::IntakeAirTemperature, pid_05::EngineCoolantTemperature,
        },
        supported::mode01::{SupportedPid01to20, discover},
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

    let mut pids = [0u8; 256];
    let mut count = 0;
    discover(
        |base| {
            bus.query_mode01_raw(base, |data| {
                println!("01 {base:02X}: {data:02X?}");
                Ok(SupportedPid01to20::decode(data)?)
            })
        },
        |pid| {
            pids[count] = pid;
            count += 1;
        },
    )?;
    let supported = &pids[..count];
    println!("Supported data PIDs: {supported:02X?}");
    if supported.is_empty() {
        return Ok(());
    }

    loop {
        for &pid in supported {
            match pid {
                EngineCoolantTemperature::PID => show::<EngineCoolantTemperature>(&bus),
                FuelPressure::PID => show::<FuelPressure>(&bus),
                EngineSpeed::PID => show::<EngineSpeed>(&bus),
                VehicleSpeed::PID => show::<VehicleSpeed>(&bus),
                TimingAdvance::PID => show::<TimingAdvance>(&bus),
                IntakeAirTemperature::PID => show::<IntakeAirTemperature>(&bus),
                _ => {
                    if let Err(error) = bus.query_mode01_raw(pid, |data| {
                        println!("PID {pid:02X}: {data:02X?}");
                        Ok(())
                    }) {
                        eprintln!("PID {pid:02X}: {error:?}");
                    }
                }
            }
        }
        println!("---");
        std::thread::sleep(Duration::from_millis(500));
    }
}
