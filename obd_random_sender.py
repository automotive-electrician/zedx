import random
import time

import can

INTERFACE = "vcan0"
ECU_ID = 0x7E8
GAP_MS = 100

PID_CONFIG = {
    0x05: (1, lambda: random.randint(0, 255)),
    0x0A: (1, lambda: random.randint(0, 255)),
    0x0C: (2, lambda: random.randint(0, 65535)),
}


def build_response(pid, data_bytes):
    pci = 2 + len(data_bytes)
    payload = [pci, 0x41, pid] + data_bytes
    payload += [0x00] * (8 - len(payload))
    return payload


def decode(pid, value):
    if pid == 0x0C:
        return f"{value / 4.0:.2f} RPM"
    if pid == 0x05:
        return f"{value - 40} °C"
    if pid == 0x0A:
        return f"{value * 3} kPa"
    return str(value)


def main():
    bus = can.interface.Bus(channel=INTERFACE, interface="socketcan")
    print(f"Simulating ECU responses on {INTERFACE} (ID=0x{ECU_ID:03X})...")

    try:
        while True:
            for pid, (n_bytes, gen_value) in PID_CONFIG.items():
                value = gen_value()

                if n_bytes == 1:
                    data_bytes = [value]
                else:
                    data_bytes = [(value >> 8) & 0xFF, value & 0xFF]

                payload = build_response(pid, data_bytes)

                msg = can.Message(
                    arbitration_id=ECU_ID,
                    data=payload,
                    is_extended_id=False,
                )
                bus.send(msg)

                info = decode(pid, value)
                print(
                    f"PID=0x{pid:02X}  Data={bytes(payload).hex(' ').upper()}  ({info})"
                )
                time.sleep(GAP_MS / 1000.0)

    except KeyboardInterrupt:
        print("\nStopped.")
    finally:
        bus.shutdown()


if __name__ == "__main__":
    main()
