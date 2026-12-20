import time

import hid

#from utils import utils

VENDOR_ID = 0x0C45
PRODUCT_ID = 0x800A
WIRED_COMMAND_USAGE_PAGE = 0xFF13
COMMAND_LENGTH = 64


class device_commication:
    def __init__(self):
        self._device = hid.Device(path=self._find_device(WIRED_COMMAND_USAGE_PAGE))

    def send(self, packet, delay=0.035):
        """Write one 64-byte packet as a feature report. No reply check."""
        time.sleep(delay)

        packet = bytes(packet)
        assert len(packet) == COMMAND_LENGTH

        self._device.send_feature_report(b"\x00" + packet)

    def confirm(self, packet):
        """Send a command packet and wait for its acknowledgement."""
        self.send(packet)

        for _ in range(6):
            time.sleep(0.05)

            report = self._device.get_feature_report(0, 65)

            # if the first byte is 0, ignore it so report[0] is the first byte
            if report and report[0] == 0:
                report = report[1:]

            valid_reply = len(report) >= 4
            has_echoed = report[0] == packet[0] and report[1] == packet[1]
            has_accepted = report[3] == 1

            # has packet been acknowledged?
            if valid_reply and has_echoed and has_accepted:
                return

        raise RuntimeError(f"no ack for opcode {packet[1]:#x}")

    def exchange(self, packet):
        """Send, then read and discard the reply (used for data pages)."""
        self.send(packet)
        self._device.get_feature_report(0, 65)

    # def live_begin(self):
    #     self._live(utils.packet(0x04, 0x18))
    #     self._live(utils.packet(0x04, 0x28, 1))
    #     self._live(utils.time_page())
    #     self._live(utils.packet(0x04, 0x02))
    #     time.sleep(0.2)

    def close(self):
        self._device.close()

#     def _live(self, packet, delay=0):
#         self.send(packet, delay=delay)
# 
#         time.sleep(0.007)
# 
#         try:
#             self._device.get_feature_report(0, 65)
#         except hid.HIDException:
#             pass

    def _find_device(self, page, usage=None):
        """Find the hidraw path for a usage page (paths change between replugs)."""
        for d in hid.enumerate(VENDOR_ID, PRODUCT_ID):
            if d["usage_page"] == page and (usage is None or d["usage"] == usage):
                return d["path"]

        raise RuntimeError(f"no interface with usage page {page:#x}")
