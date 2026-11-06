from pathlib import Path
p=Path('examples/demo.mid');p.write_bytes(b'MThd\0\0\0\x06\0\0\0\x01\x01\xe0MTrk\0\0\0\x0b'+bytes([0,0x90,60,100,1,62,90,0,0xff,0x2f,0]));print('Created synthetic two-note MIDI file')
