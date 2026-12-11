JOB Network

@ dns-record-change | DNS record change
S DNS and addresses
I Changes a DNS record with a way back. Lower the TTL a day before so a mistake does not stick in
I caches.
V NAME | Record name | | !
V NEW_VALUE | New value | | !
- current | Current value and TTL | shell
e Current record and TTL written down
c sh
| dig +noall +answer {{NAME}}
f old | Old value | text | !
- ttl | Lower the TTL | manual
e TTL lowered to 300 a day before the change
- change | Change | manual | medium
e Record set to {{NEW_VALUE}}
x Set the record back to the old value
- check | Check from outside | shell
e Every authoritative server and a public resolver return the new value
c sh
| dig +short {{NAME}} @1.1.1.1
| for ns in $(dig +short NS example.test); do dig +short {{NAME}} @$ns; done
- ttl-back | TTL back | manual
e TTL raised again after a day

@ dhcp-scope-exhausted | DHCP scope exhausted
S DNS and addresses
I New devices get no address. Find who took the leases before enlarging the scope: sometimes it is a
I loop or a rogue device.
V SCOPE | Scope | | !
- usage | Usage | manual
e Leases used and free
f pct | Used (%) | number | !
- who | Who holds the leases | manual
e Lease list exported; unknown or repeated MACs found
- fix | Fix | gate
e Agreed: shorten the lease time, remove stale leases, enlarge the scope, or block a device
- check | Check | manual
e New devices get addresses

@ firewall-rule-change | Firewall rule change
S Firewall and VPN
I Opens or closes a flow with a ticket that names source, destination, port and owner. The rule is
I as narrow as possible and has a review date.
V REQUEST | Request ticket | | !
- request | The request | manual
e Source, destination, port, protocol, reason and owner written in {{REQUEST}}
- review | Security review | gate
e Security approved the flow
- backup | Save the current config | manual
e Firewall config exported before the change
- apply | Apply | manual | medium
e Rule added with a comment naming {{REQUEST}}
x Remove the rule or restore the saved config
- test | Test | shell
e The flow works from the source; the rest still blocked
c sh
| nc -vz <destination> <port>
- record | Record | manual
e Rule in the register with its review date

@ vpn-site-to-site-down | Site-to-site VPN down
S Firewall and VPN
T 15-45 minutes | on alert | the network engineer on call
I The tunnel to another site is down. Check phase 1, then phase 2, then the internet link on each
I side; call the other side early.
V PEER | Remote peer | | !
- status | Tunnel status | manual
e Phase 1 and phase 2 state on both ends
- link | Internet link | shell
e The peer's public address answers
c sh
| ping -c 5 {{PEER}}
- logs | Logs | manual
e The IKE error found: proposal mismatch, expired certificate, changed address, pre-shared key
f error | Error | text
- other-side | Talk to the other side | manual
e The other site's engineer checked their end
- fix | Fix | manual | medium
e Cause fixed; tunnel up
- traffic | Traffic | manual
e Applications across the tunnel work

@ switch-firmware-upgrade | Network switch firmware upgrade
S Switching and routing
I Upgrades a switch in a window, with the config saved and the old image kept to boot back to.
V SWITCH | Switch | | !
- backup | Save config | manual
e Running config saved off the switch
- image | New image | manual
e Image copied; checksum matches the vendor's
- go | GO | gate
e Window agreed; users of the switch told
- upgrade | Upgrade and reload | manual | high
e Switch back on the new version
x Boot the previous image
- check | Check | manual
e Ports up as before; no errors on uplinks; spanning tree as before

@ network-outage-triage | Network outage: first checks
S Switching and routing
T 10 minutes | on a report | the network engineer on call
I Users cannot reach something. Work out how wide the problem is and where it starts, layer by
I layer, before changing anything.
V TARGET | What cannot be reached | | !
- scope | How wide | manual
e Who is affected: one user, one site, everyone
f scope | Scope | choice | ! | One user, One site or VLAN, Everyone
- path | Path | shell
e Where the path stops
c sh
| traceroute {{TARGET}}
| mtr -rwc 20 {{TARGET}}
- dns | DNS | shell
e Name resolves to the right address
c sh
| dig +short {{TARGET}}
- recent | Recent changes | manual
e Changes of the last day on the path checked
- escalate | Escalate or fix | gate
e Agreed: roll back a change, call the provider, or fix locally

@ wifi-coverage-complaint | Wi-Fi complaint at a site
S Switching and routing
I Users say the Wi-Fi is bad in some place. Measure before moving access points.
V SITE | Site and area | | !
- where | Where and when | manual
e Rooms, times and devices affected
- measure | Measure | manual
e Signal and interference measured in the area
- controller | Controller view | manual
e Client counts, channel use and retries on the nearby access points
- fix | Fix | manual | medium
e Channels or power adjusted, or an access point added
- check | Check with the users | manual
e The users confirm it is better

@ load-balancer-pool-member | Load balancer pool member taken out and back
S Switching and routing
I Takes a server out of a load balancer pool for maintenance without dropping user sessions.
V POOL | Pool | | !
V MEMBER | Member | | !
- drain | Drain | manual | medium
e Member disabled for new connections; existing ones finish
- wait | Wait for zero | manual
e Active connections on the member zero
- work | The work | manual | high
e Maintenance done
- health | Health check | manual
e Health check passes on the member
- enable | Enable | manual
e Member receives traffic again
