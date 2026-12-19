from datetime import datetime


class utils:
    def time_page():
        t = datetime.now()
        p = bytearray(64)
        p[1], p[2] = 0x01, 0x5A
        p[3] = t.year - 2000
        p[4:9] = bytes([t.month, t.day, t.hour, t.minute, t.second])
        p[10] = t.isoweekday() % 7  # Sunday = 0
        p[62], p[63] = 0xAA, 0x55
        return p

    def packet(a, b, pages=0):
        """A 64-byte command packet: [0]=a (0x04), [1]=opcode, [8]=page count."""
        p = bytearray(64)
        p[0], p[1], p[8] = a, b, pages
        return p
