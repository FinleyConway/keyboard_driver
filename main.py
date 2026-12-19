import time
from datetime import datetime
from enum import Enum

import hid

VENDOR_ID = 0x0C45
PRODUCT_ID = 0x800A
WIRED_COMMAND_USAGE_PAGE = 0xFF13
WIRED_RAW_USAGE_PAGE = 0xFF68
VENDOR_USAGE = 0x61

COMMAND_LENGTH = 64

"""
https://github.com/VitalyArt/Aula-F75-Max-Driver/blob/main/docs/DEVELOPMENT.md
https://github.com/VitalyArt/Aula-F75-Max-Driver/blob/325d3815eefb509eb9c33cd186b61210217b3d6d/android/app/src/main/java/com/vitalyart/aulaf75maxdriver/AulaBackend.kt#L65
https://github.com/VitalyArt/Aula-F75-Max-Driver/blob/325d3815eefb509eb9c33cd186b61210217b3d6d/Sources/AulaLinuxHID/LinuxHIDBackend.swift#L74
https://github.com/VitalyArt/Aula-F75-Max-Driver/blob/325d3815eefb509eb9c33cd186b61210217b3d6d/Sources/AulaCore/AulaCore.swift
"""


class lighting_modes(Enum):
    LED_OFF = 0
    STATIC = 1
    SINGLE_ON = 2
    SINGLE_OFF = 3
    GLITTERING = 4
    FALLING = 5
    COLOURFUL = 6
    BREATH = 7
    SPECTRUM = 8
    OUTWARD = 9
    SCROLLING = 10
    ROLLING = 11
    ROTATING = 12
    EXPLODE = 13
    LAUNCH = 14
    RIPPLES = 15
    FLOWING = 16
    PULSATING = 17
    TILT = 18
    SHUTTLE = 19


def create_time_packet():
    time = datetime.now()
    packet = bytearray(COMMAND_LENGTH)

    packet[1] = 0x01
    packet[2] = 0x5A
    packet[3] = 0x1A

    packet[4] = time.month
    packet[5] = time.day

    packet[6] = time.hour
    packet[7] = time.minute
    packet[8] = time.second

    packet[10] = time.isoweekday() % 7

    packet[62] = 0xAA
    packet[63] = 0x55

    return bytes(packet)


# paths can change between replugs and reboots
def find(page, usage=None):
    for d in hid.enumerate(VENDOR_ID, PRODUCT_ID):
        if d["usage_page"] == page and (usage is None or d["usage"] == usage):
            return d["path"]
    raise RuntimeError(f"no interface with usage page {page:#x}")


def pkt(a, b, pages=0):
    p = bytearray(64)
    p[0], p[1], p[8] = a, b, pages
    return p


class Kbd:
    def __init__(self):
        self.dev = hid.Device(path=find(WIRED_COMMAND_USAGE_PAGE))

    def send(self, packet, delay=0.035):
        time.sleep(delay)
        packet = bytes(packet)
        assert len(packet) == 64
        self.dev.send_feature_report(b"\x00" + packet)

    def exchange(self, packet):
        self.send(packet)
        self.dev.get_feature_report(0, 65)

    def confirm(self, packet):
        self.send(packet)
        for _ in range(6):
            time.sleep(0.05)
            r = self.dev.get_feature_report(0, 65)
            if r and r[0] == 0:
                r = r[1:]
            if len(r) >= 4 and r[0] == packet[0] and r[1] == packet[1] and r[3] == 1:
                return
        raise RuntimeError(f"no ack for opcode {packet[1]:#x}")

    def close(self):
        self.dev.close()

    def set_lighting(
        self, mode, rgb, brightness=3, speed=3, direction=0, colorful=False
    ):
        block = bytearray(64)
        block[0] = mode
        if mode:
            block[1:4] = bytes(rgb)
            block[8] = int(colorful)
            block[9], block[10], block[11] = brightness, speed, direction
        block[14], block[15] = 0xAA, 0x55
        self.confirm(pkt(0x04, 0x18))
        self.confirm(pkt(0x04, 0x13, 1))
        self.send(block)
        time.sleep(0.04)
        self.confirm(pkt(0x04, 0x02))
        self.send(pkt(0x04, 0xF0))

    def sync_time(self):
        t = datetime.now()
        self.confirm(pkt(0x04, 0x18))
        self.confirm(pkt(0x04, 0x28, 1))
        p = bytearray(64)
        p[1], p[2] = 0x01, 0x5A
        p[3] = t.year - 2000
        p[4:9] = bytes([t.month, t.day, t.hour, t.minute, t.second])
        p[10] = t.isoweekday() % 7
        p[62], p[63] = 0xAA, 0x55
        self.exchange(p)  # was self.confirm(p)
        self.confirm(pkt(0x04, 0x02))


def main():
    # cmd = hid.Device(path=find(WIRED_COMMAND_USAGE_PAGE))
    # raw = hid.Device(path=find(WIRED_RAW_USAGE_PAGE, VENDOR_USAGE))

    # print(cmd.manufacturer, cmd.product)

    # data = cmd.read(128, timeout=1000)
    # print(data.hex() if data else "nothing (expected)")

    kb = Kbd()
    # kb.sync_time()

    try:
        kb.set_lighting(mode=4, rgb=(255, 0, 0))
    finally:
        kb.close()


if __name__ == "__main__":
    main()
