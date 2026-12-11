JOB Systems

@ linux-high-load | Linux server with high load
S Linux
T 10-20 minutes | on alert | the sysadmin on call
I The load average is high. Find out whether it is CPU, disk I/O or memory before restarting
I anything: the answer decides who fixes it.
V HOST | Server | | !
- overview | Overview | shell
e Load, CPU split (user, system, iowait), memory and swap written down
c sh
| ssh {{HOST}} "uptime; vmstat 1 5; free -h"
f kind | Main pressure | choice | ! | CPU, Disk I/O, Memory and swap, Not clear
- processes | Top processes | shell
e The processes using the most CPU or memory
c sh
| ssh {{HOST}} "ps aux --sort=-%cpu | head -10; ps aux --sort=-%mem | head -10"
- io | Disk I/O | shell
e Busy disks and the processes behind them
c sh
| ssh {{HOST}} "iostat -xz 1 3; sudo iotop -b -o -n 3 | head -20"
- act | Act | gate
e Agreed with the service owner: wait, restart the service, move a job, or add resources
- check | Check | shell
e Load back to its usual level
c sh
| ssh {{HOST}} "uptime"

@ linux-oom-killer | Linux process killed by the OOM killer
S Linux
I The kernel ran out of memory and killed a process. Find which one, what used the memory, and
I set a limit so the next time it is not the database that dies.
V HOST | Server | | !
- find | Find the kill | shell
e The killed process and the time
c sh
| ssh {{HOST}} "journalctl -k | grep -iE 'out of memory|oom-kill' | tail -10"
f killed | Process killed | text | !
- who | Who used the memory | shell
e The largest processes now, and in the OOM report
c sh
| ssh {{HOST}} "ps aux --sort=-rss | head -10"
- restart | Restart what died | shell | medium
e The killed service running again
c sh
| ssh {{HOST}} "sudo systemctl restart <service>; systemctl status <service> --no-pager"
- limit | Limit the culprit | manual | medium
e A memory limit (systemd MemoryMax, container limit) on the process that grew, or more memory
- watch | Watch | manual
e No new OOM in a week

@ linux-service-wont-start | Linux service does not start
S Linux
I systemctl start fails. Read the unit's own log first; most causes are a config error, a port in
I use, a permission or a full disk.
V HOST | Server | | !
V UNIT | systemd unit | | !
- status | Status and log | shell
e The error message found
c sh
| ssh {{HOST}} "systemctl status {{UNIT}} --no-pager; journalctl -u {{UNIT}} -n 50 --no-pager"
f error | Error | text | !
- config | Config test | shell
e The program's own config test passes (nginx -t, sshd -t, named-checkconf...)
- ports | Port and disk | shell
e Port free; disk and inodes not full
c sh
| ssh {{HOST}} "ss -ltnp; df -h; df -i"
- fix | Fix | manual | medium
e Cause fixed
- start | Start | shell
e Unit active (running), enabled at boot
c sh
| ssh {{HOST}} "sudo systemctl start {{UNIT}} && systemctl is-active {{UNIT}} && systemctl is-enabled {{UNIT}}"

@ linux-filesystem-readonly | Linux filesystem remounted read-only
S Linux
T 30-60 minutes | on alert | the sysadmin on call
I The kernel remounted a filesystem read-only after I/O errors. Do not remount read-write before
I knowing why: the disk may be failing.
V HOST | Server | | !
V MOUNT | Mount point | | !
- errors | Kernel errors | shell
e I/O or filesystem errors found and the device named
c sh
| ssh {{HOST}} "dmesg -T | grep -iE 'error|read-only|ext4|xfs' | tail -30; mount | grep {{MOUNT}}"
- disk | Disk health | shell
e SMART status and storage errors checked
c sh
| ssh {{HOST}} "sudo smartctl -a /dev/sdX | grep -iE 'overall|reallocated|pending'"
- stop | Stop the services on it | shell | medium
e Services using {{MOUNT}} stopped
- fsck | Check the filesystem | shell | high
e fsck or xfs_repair run on the unmounted device
c sh
| ssh {{HOST}} "sudo umount {{MOUNT}} && sudo fsck -f /dev/sdX1"
- remount | Mount and start | shell | medium
e Mounted read-write; services back
- disk-swap | Replace the disk if failing | manual
e A ticket to replace the disk; data checked against backups

@ linux-kernel-upgrade | Linux kernel upgrade with reboot
S Linux
I A new kernel needs a reboot. Keep the old kernel installed as the way back, and make sure the
I server's console is reachable before rebooting.
V HOST | Server | | !
- console | Console reachable | manual
e Out-of-band console (iLO, iDRAC, hypervisor console) tested
- install | Install | shell | medium
e New kernel installed; old one kept
c sh
| ssh {{HOST}} "sudo apt-get install -y linux-image-generic || sudo dnf -y update kernel"
- drain | Drain | manual | medium
e Load moved away or users told
- reboot | Reboot | shell | high
e Server back on the new kernel
x Boot the previous kernel from the boot menu
c sh
| ssh {{HOST}} "sudo reboot"; sleep 90; ssh {{HOST}} "uname -r; uptime"
- services | Services | shell
e No failed units
c sh
| ssh {{HOST}} "systemctl --failed --no-legend"

@ linux-lvm-extend | Linux logical volume extended
S Linux
I More room for a filesystem on LVM, online. Check the volume group has free extents, or add a disk
I to it first.
V HOST | Server | | !
V LV | Logical volume (vg/lv) | | !
V ADD | Size to add | +20G | !
- free | Free space in the VG | shell
e VFree at least {{ADD}}
c sh
| ssh {{HOST}} "sudo vgs; sudo lvs"
- disk | Add a disk if needed | shell | medium
e New disk added to the VG
c sh
| ssh {{HOST}} "sudo pvcreate /dev/sdX && sudo vgextend <vg> /dev/sdX"
- extend | Extend and grow the filesystem | shell | medium
e LV extended and the filesystem grown in one step
c sh
| ssh {{HOST}} "sudo lvextend -r -L {{ADD}} /dev/{{LV}}"
- check | Check | shell
e df shows the new size
c sh
| ssh {{HOST}} "df -h"

@ linux-user-access | Linux user account created
S Linux
I A personal account with an SSH key and sudo only if approved. No shared accounts, no passwords
I over chat.
V HOST | Server | | !
V USERNAME | User | | !
- approve | Approved | gate
e The server owner approved, with or without sudo
- create | Create | shell | medium
e Account created with the public key the person sent
x sudo userdel -r {{USERNAME}}
c sh
| ssh {{HOST}} "sudo useradd -m -s /bin/bash {{USERNAME}} && sudo install -d -m 700 -o {{USERNAME}} /home/{{USERNAME}}/.ssh"
| ssh {{HOST}} "echo '<public key>' | sudo tee /home/{{USERNAME}}/.ssh/authorized_keys && sudo chown {{USERNAME}}: /home/{{USERNAME}}/.ssh/authorized_keys"
- sudo | Sudo if approved | shell | medium
e Member of the sudo group only if approved
- test | The person logs in | manual
e The person confirmed the login works
- inventory | Inventory | manual
e Access recorded with a review date

@ cron-job-failed | Scheduled job failed (cron or systemd timer)
S Linux
I A nightly job did not run or failed. Check whether it ran, its exit code and output, and whether
I running it again by hand is safe.
V HOST | Server | | !
V JOB | Job | | !
- ran | Did it run | shell
e Last run time and exit status found
c sh
| ssh {{HOST}} "grep CRON /var/log/syslog | grep {{JOB}} | tail; systemctl list-timers --all | grep {{JOB}}"
- output | Its output | shell
e Error message read
- fix | Fix | manual | medium
e Cause fixed
- rerun | Run it again if safe | shell | medium
e Ran by hand as the same user, with the same environment, and succeeded
- monitor | Monitor it | manual
e A check alerts when the job does not run (dead man's switch)

@ windows-server-patching | Windows Server patching
S Windows
I Monthly updates on a Windows server: a snapshot or backup first, updates, a reboot in the window,
I and a check of the services afterwards.
V HOST | Server | | !
- snapshot | Snapshot or backup | manual
e A VM snapshot or a recent backup exists
- pending | Updates pending | shell
e The list of updates to install
c powershell
| Invoke-Command -ComputerName {{HOST}} { Get-WindowsUpdate }
- install | Install | shell | medium
e Updates installed
c powershell
| Invoke-Command -ComputerName {{HOST}} { Install-WindowsUpdate -AcceptAll -IgnoreReboot }
- reboot | Reboot | shell | high
e Server back up
x Uninstall the update (wusa /uninstall /kb:<n>) or revert the snapshot
c powershell
| Restart-Computer -ComputerName {{HOST}} -Wait -For PowerShell -Timeout 900
- services | Services | shell
e Automatic services running; event log without new errors
c powershell
| Get-Service -ComputerName {{HOST}} | Where-Object { $_.StartType -eq 'Automatic' -and $_.Status -ne 'Running' }
- snapshot-remove | Remove the snapshot | manual
e Snapshot deleted after a day

@ windows-disk-full | Windows disk C: almost full
S Windows
I C: is filling up. Clean the safe things first (temp, update cache, old logs) and find what grew.
V HOST | Server | | !
- measure | Measure | shell
e Free space before
c powershell
| Get-CimInstance Win32_LogicalDisk -ComputerName {{HOST}} | Select DeviceID, @{n='FreeGB';e={[int]($_.FreeSpace/1GB)}}
f free-before | Free before (GB) | number | !
- find | What grew | manual
e The largest folders found (TreeSize, WizTree or du)
- clean | Clean the safe things | shell | medium
e Temp folders and the component store cleaned
c powershell
| Invoke-Command -ComputerName {{HOST}} { Dism.exe /Online /Cleanup-Image /StartComponentCleanup; Remove-Item C:\Windows\Temp\* -Recurse -Force -ErrorAction SilentlyContinue }
- check | Check | shell
e Free space after
f free-after | Free after (GB) | number | !

@ active-directory-account-locked | Active Directory account locked out again and again
S Windows
I An account locks out repeatedly. Usually an old password saved somewhere (a phone, a mapped
I drive, a service). Find the source in the domain controller logs.
V USERNAME | Account | | !
- status | Status | shell
e Locked state and bad password count
c powershell
| Get-ADUser {{USERNAME}} -Properties LockedOut, BadLogonCount, LastBadPasswordAttempt
- source | Source of the lockouts | shell
e The machine that sends the bad passwords (event 4740 on the PDC)
c powershell
| Get-WinEvent -ComputerName (Get-ADDomain).PDCEmulator -FilterHashtable @{LogName='Security';Id=4740} -MaxEvents 20 |
|   Where-Object { $_.Properties[0].Value -eq '{{USERNAME}}' } | Select TimeCreated, @{n='From';e={$_.Properties[1].Value}}
f source | Source machine | text | !
- fix | Fix the source | manual
e The old password removed from the device or service
- unlock | Unlock | shell
e Account unlocked
c powershell
| Unlock-ADAccount {{USERNAME}}
- watch | Watch | manual
e No lockout the next day

@ vmware-host-maintenance | VMware ESXi host maintenance
S Virtualization and storage
I Puts an ESXi host in maintenance mode so its VMs move away with vMotion, does the work, and brings
I it back.
V ESXI_HOST | ESXi host | | !
- capacity | Room in the cluster | manual
e The other hosts can run the VMs (CPU, memory, HA admission control)
- enter | Enter maintenance mode | shell | medium
e Host in maintenance; no VM left on it
c powershell
| Set-VMHost -VMHost {{ESXI_HOST}} -State Maintenance -Evacuate
- work | The work | manual | high
e Patch, firmware or hardware work done
- exit | Exit maintenance | shell
e Host connected; DRS moves VMs back
c powershell
| Set-VMHost -VMHost {{ESXI_HOST}} -State Connected
- check | Check | manual
e No alarms on the host; vSAN or datastores healthy

@ vm-snapshot-cleanup | Old VM snapshots cleaned up
S Virtualization and storage
I Snapshots are not backups and slow the VM as they grow. Find old ones, ask their owners, and
I remove them.
- list | List old snapshots | shell
e Snapshots older than 3 days with size and owner
c powershell
| Get-VM | Get-Snapshot | Where-Object { $_.Created -lt (Get-Date).AddDays(-3) } | Select VM, Name, Created, SizeGB
f count | Old snapshots | number | !
- owners | Ask the owners | manual
e Each owner said keep (with a date) or remove
- remove | Remove | shell | medium
e Agreed snapshots removed; consolidation finished
c powershell
| Get-VM <vm> | Get-Snapshot -Name '<name>' | Remove-Snapshot -Confirm:$false
- check | Check | manual
e No VM needs consolidation

@ backup-job-failed | Backup job failed
S Backup
T 15-30 minutes | on alert | the backup admin
I Last night's backup of a server failed. Find why, run it again, and check how long the server has
I been without a good backup.
V CLIENT | Server not backed up | | !
- last-good | Last good backup | manual
e Date of the last good backup of {{CLIENT}}
f last-good | Last good backup | datetime | !
- error | Error | manual
e The error from the backup tool's log
f error | Error | text | !
- fix | Fix | manual | medium
e Cause fixed: agent, credentials, space, network, a locked file
- rerun | Run it again | manual
e Backup completed
- risk | Risk if it fails again | gate
e If it cannot run today, the owner knows and accepts the gap

@ storage-nas-share-full | NAS share or volume almost full
S Backup
I A file share is almost full. Find the big and old files and agree with the owners what goes,
I before buying space.
V SHARE | Share or volume | | !
- measure | Measure | manual
e Used and free space; quota if any
f pct | Used (%) | number | !
- largest | Largest folders | shell
e The 20 largest folders and their owners
c sh
| du -h --max-depth=2 /mnt/{{SHARE}} | sort -h | tail -20
- owners | Owners agree | gate
e Owners agreed what to archive or delete
- clean | Clean | manual | medium
e Agreed files archived or deleted
- grow | Grow if still needed | manual
e Volume or quota grown

@ server-decommission | Server decommission
S Lifecycle
T a few weeks from start to end | per server | the sysadmin
I Retires a server without surprises: switch it off before deleting anything, wait to see who
I complains, and only then wipe it and remove it from every inventory.
V HOST | Server | | !
- who | Who and what uses it | manual
e Services, DNS names, firewall rules, monitoring, backups and owners listed
- approve | Owner approves | gate
e The owner approved the date
- off | Switch off, keep the disks | shell | medium
e Server stopped (not deleted); a final backup kept
x Start it again
c sh
| ssh {{HOST}} "sudo shutdown -h now"
- wait | Wait | manual
e Two to four weeks with no complaint
- remove | Remove everywhere | manual | high
e Removed from DNS, monitoring, backups, firewall, CMDB, licences, and the disks wiped with a certificate
f wiped | Wipe certificate or ticket | text | !

@ hardware-disk-replacement | Failed disk replaced in a RAID array
S Lifecycle
I A disk failed in a RAID. Replace it with the same size or larger, with the vendor's help if under
I warranty, and watch the rebuild.
V HOST | Server | | !
- identify | Identify the disk | shell
e Slot and serial of the failed disk; array still degraded, not failed
c sh
| ssh {{HOST}} "sudo ssacli ctrl all show config || cat /proc/mdstat"
f slot | Slot | text | !
- order | Replacement | manual
e Replacement disk ordered or taken from stock
- swap | Swap | manual | high
e The right disk swapped (locate LED on); never the healthy one
- rebuild | Rebuild | shell
e Rebuild finished; array OK
c sh
| ssh {{HOST}} "cat /proc/mdstat"
- rma | Return the old disk | manual
e Old disk wiped or destroyed per policy; RMA sent
