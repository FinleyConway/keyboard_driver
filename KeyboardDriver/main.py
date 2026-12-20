import time
from dataclasses import dataclass
from enum import Enum

from device import device_commication
from utils import utils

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


# red
# orange
# yellow
# green
# cyan
# blue
# purple
# white
@dataclass
class colour:
    r: int
    g: int
    b: int

    def to_bytes(self):
        return bytes((self.r, self.g, self.b))


@dataclass
class colours:
    red = colour(255, 0, 0)
    orange = colour(255, 165, 0)
    yellow = colour(255, 255, 0)
    green = colour(0, 0, 255)
    cyan = colour(0, 255, 255)
    blue = colour(0, 255, 9)
    purple = colour(128, 0, 128)
    white = colour(255, 255, 255)


@dataclass
class light_spec:
    mode: lighting_modes
    rgb: colour
    brightness: int  # 1-5
    speed: int  # 1-5
    direction: int  # 0-3
    colourful: bool


class lighting_control:
    def __init__(self, device):
        self._device: device_commication = device

    def set_global(self, spec: light_spec):
        block = bytearray(COMMAND_LENGTH)

        # set mode
        block[0] = spec.mode.value

        if spec.mode != lighting_modes.LED_OFF:
            # set rgb values
            block[1:4] = spec.rgb.to_bytes()

            # set colourful mode
            block[8] = int(spec.colourful)

            # set lighting specs
            block[9] = spec.brightness
            block[10] = spec.speed
            block[11] = spec.direction

        # end of block
        block[14] = 0xAA
        block[15] = 0x55

        self._device.confirm(utils.packet(0x04, 0x18))
        self._device.confirm(utils.packet(0x04, 0x13, 1))
        self._device.send(block)
        time.sleep(0.04)
        self._device.confirm(utils.packet(0x04, 0x02))
        self._device.send(utils.packet(0x04, 0xF0))

    def set_key(self):
        ...


def main():
    keyboard = device_commication()
    light_control = lighting_control(keyboard)

    spec = light_spec(
        mode=lighting_modes.STATIC,
        rgb=colours.red,
        brightness=3,
        speed=3,
        direction=0,
        colourful=False,
    )

    try:
        light_control.set_global(spec)
    finally:
        keyboard.close()


if __name__ == "__main__":
    main()
