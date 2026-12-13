import random

import can

INTERFACE = "vcan0"
REQUEST_ID = 0x7E0
RESPONSE_ID = 0x7E8

# مقدار خام فعلی هر PID (بایت‌های خام، نه مقدار فیزیکی)
state = {
    0x05: 123,  # coolant: 123-40 = 83 °C
    0x0A: 100,  # fuel pressure: 100*3 = 300 kPa
    0x0C: 4000,  # rpm: 4000/4 = 1000
    0x0D: 0,  # speed
    0x0E: 144,  # timing advance: 8°
    0x0F: 65,  # intake air: 25 °C
}
SIZES = {0x05: 1, 0x0A: 1, 0x0C: 2, 0x0D: 1, 0x0E: 1, 0x0F: 1}


def supported_mask(base):
    mask = 0
    for pid in state:
        if base < pid <= base + 0x20:
            mask |= 1 << (0x20 - (pid - base))
    return mask


def step():
    """مقادیر را کمی تکان بده تا شبیه ECU واقعی باشد."""
    state[0x05] = min(255, max(0, state[0x05] + random.randint(-1, 1)))
    state[0x0A] = min(255, max(0, state[0x0A] + random.randint(-2, 2)))
    state[0x0C] = min(65535, max(0, state[0x0C] + random.randint(-200, 200)))
    state[0x0D] = min(255, max(0, state[0x0D] + random.randint(-2, 2)))
    state[0x0E] = min(255, max(0, state[0x0E] + random.randint(-2, 2)))
    state[0x0F] = min(255, max(0, state[0x0F] + random.randint(-1, 1)))


def pad(payload):
    return payload + [0x00] * (8 - len(payload))


def positive(mode, pid, data):
    return pad([2 + len(data), mode + 0x40, pid] + data)


def negative(mode, nrc):
    return pad([0x03, 0x7F, mode, nrc])


def handle(data):
    pci = data[0]
    if pci >> 4 != 0 or pci < 2 or len(data) < 3:
        return None  # فقط single frame معتبر

    mode, pid = data[1], data[2]
    if mode != 0x01:
        return negative(mode, 0x11)  # service not supported

    if pid in (0x00, 0x20, 0x40, 0x60, 0x80, 0xA0, 0xC0):
        return positive(mode, pid, list(supported_mask(pid).to_bytes(4, "big")))

    if pid in state:
        step()
        value = state[pid]
        if SIZES[pid] == 1:
            return positive(mode, pid, [value])
        return positive(mode, pid, [(value >> 8) & 0xFF, value & 0xFF])

    return negative(mode, 0x12)  # sub-function / PID not supported


def main():
    bus = can.interface.Bus(channel=INTERFACE, interface="socketcan")
    bus.set_filters([{"can_id": REQUEST_ID, "can_mask": 0x7FF, "extended": False}])
    print(
        f"ECU simulator on {INTERFACE}: listening 0x{REQUEST_ID:03X}, answering 0x{RESPONSE_ID:03X}"
    )

    try:
        for msg in bus:
            reply = handle(list(msg.data))
            if reply is None:
                continue
            bus.send(
                can.Message(
                    arbitration_id=RESPONSE_ID, data=reply, is_extended_id=False
                )
            )
            print(
                f"REQ {bytes(msg.data).hex(' ').upper()}  ->  RES {bytes(reply).hex(' ').upper()}"
            )
    except KeyboardInterrupt:
        print("\nStopped.")
    finally:
        bus.shutdown()


if __name__ == "__main__":
    main()
