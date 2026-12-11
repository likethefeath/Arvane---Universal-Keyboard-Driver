import struct

manifest = b'''<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity
        type="win32"
        name="Microsoft.Windows.Common-Controls"
        version="6.0.0.0"
        processorArchitecture="*"
        publicKeyToken="6595b64144ccf1df"
        language="*"
      />
    </dependentAssembly>
  </dependency>
</assembly>'''

empty_hdr = struct.pack('<IIHHIIII', 0, 0x20, 0xFFFF, 0, 0xFFFF, 0, 0, 0)
data_size = len(manifest)
hdr_size = 32
entry_hdr = struct.pack('<IIHHHHIIII', data_size, hdr_size, 0xFFFF, 24, 0xFFFF, 1, 0, 0x0030, 0, 0)
pad = (4 - (data_size % 4)) % 4
res_data = empty_hdr + entry_hdr + manifest + (b'\x00' * pad)

with open('app.res', 'wb') as f:
    f.write(res_data)
print('app.res written, size:', len(res_data))
