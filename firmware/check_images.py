import sys
from pathlib import Path
from struct import unpack_from

if not __debug__:
    raise RuntimeError("Image checks require Python without -O")

def load_hex(path):
    memory = {}
    upper = 0
    for line in path.read_text().splitlines():
        assert line.startswith(':')
        record = bytes.fromhex(line[1:])
        size, address, kind = unpack_from('>BHB', record)
        data = record[4:-1]
        assert len(data) == size and sum(record) % 256 == 0
        if kind == 0:
            for i, b in enumerate(data):
                assert upper + address + i not in memory
                memory[upper + address + i] = b
        elif kind in (2,4):
            upper = int.from_bytes(data,'big') << (4 if kind == 2 else 16)
        elif kind == 1:
            return memory
        else:
            assert kind in (3,5)
    raise ValueError('Missing HEX end record')

def check(root):
    boot = load_hex(root/'bootloader.hex')
    app = load_hex(root/'zmk.hex')
    print(f'Application {min(app):#x} to {max(app):#x}, {len(app)} bytes')
    print('Bootloader pages', sorted({hex(a >> 12) for a in boot if a >= 0x26000}))
    assert not (boot.keys() & app.keys())
    assert min(app)==0x26000 and max(app)<0xec000
    assert all(a < 0x26000 or 0xf4000 <= a < 0x100000 or 0x10001000 <= a < 0x10002000 for a in boot)
    assert 0 in boot and 0xf4000 in boot
    uf2=(root/'zmk.uf2').read_bytes()
    assert len(uf2)%512 == 0
    mapped={}
    for i in range(0,len(uf2),512):
        start,magic,flags,addr,size,idx,count,family=unpack_from('<8I',uf2,i)
        assert (start,magic)==(0x0a324655,0x9e5d5157)
        assert flags & 0x2000 and family==0xada52840
        assert idx==i//512 and count*512==len(uf2)
        assert unpack_from('<I',uf2,i+508)[0]==0x0ab16f30
        assert 0 < size <= 476 and 0x26000 <= addr and addr+size<=0xec000
        for j,b in enumerate(uf2[i+32:i+32+size]):
            assert addr+j not in mapped
            mapped[addr+j]=b
    assert all(mapped[a]==b for a,b in app.items())
    assert all(b in (0,255) for a,b in mapped.items() if a not in app)
    print('UF2 matches HEX. Storage is clear.')

if __name__=='__main__':
    check(Path(sys.argv[1]))
