Some notes 

## Retrieve eversolo api urls from Android APK "EverSolo Control Center"

$ strings ~/Downloads/Eversolo\ Control_1.15.53_APKPure/com.eversolo.control/classes* | rg Control | rg '\b/' | rg -v ';' |  sed -e 's/^.//' | sort -u

## Zidoo official doc

https://www.zidoo.tv/Support/developer/


## mDNS discovery

❯ avahi-browse -ptr  _eversolo._tcp | rg host | awk -F ';' '{print $8}' | uniq


## Wake on Lan 

https://github.com/wizmo2/zidoo-player/blob/main/custom_components/zidoo/zidooaio.py

https://apidoc.zidoo.tv/319460467e0

```py
   def _wakeonlan(self) -> None:
        """Send WOL command. to known mac addresses."""
        if self._mac is not None:
            addr_byte = self._mac.split(":")
            hw_addr = struct.pack(
                "BBBBBB",
                int(addr_byte[0], 16),
                int(addr_byte[1], 16),
                int(addr_byte[2], 16),
                int(addr_byte[3], 16),
                int(addr_byte[4], 16),
                int(addr_byte[5], 16),
            )
            msg = b"\xff" * 6 + hw_addr * 16
            socket_instance = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            socket_instance.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
            socket_instance.sendto(msg, ("<broadcast>", 9))
            socket_instance.close()
```
