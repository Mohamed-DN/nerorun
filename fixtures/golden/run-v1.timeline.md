# Timeline: Synthetic service release (demo), revision 1

Run `01a25e9d-5232-7670-8113-f412948f2f52`. Runbook hash `676b3c729d407ada`.
History verified: yes, 17 events, signed by 3 devices.

| # | Time (UTC) | After start | Who | Step | What |
|---|---|---|---|---|---|
| 1 | 2025-12-06 05:46:40 | +0:00:00 | ea4a6c63 |  | created the run |
| 2 | 2025-12-06 05:47:40 | +0:01:00 | ea4a6c63 |  | invited fd172438 as an operator |
| 3 | 2025-12-06 05:48:40 | +0:02:00 | ea4a6c63 |  | invited 66be7e33 as an AI agent |
| 4 | 2025-12-06 05:49:40 | +0:03:00 | ea4a6c63 | 1 Announce change freeze | started `freeze` |
| 5 | 2025-12-06 05:50:40 | +0:04:00 | ea4a6c63 | 1 Announce change freeze | PASSED `freeze` |
| 6 | 2025-12-06 05:51:40 | +0:05:00 | ea4a6c63 | 2.1 Build the release artifact | started `build` |
| 7 | 2025-12-06 05:52:40 | +0:06:00 | ea4a6c63 | 2.1 Build the release artifact | PASSED `build` |
| 8 | 2025-12-06 05:53:40 | +0:07:00 | 66be7e33 (AI agent) | 2.2.1 Check free disk space on the demo hosts | started `disk` |
| 9 | 2025-12-06 05:54:40 | +0:08:00 | 66be7e33 (AI agent) | 2.2.1 Check free disk space on the demo hosts | PASSED `disk` (12 GB free) |
| 10 | 2025-12-06 05:55:40 | +0:09:00 | ea4a6c63 | 2.2.2 Confirm replicas are in sync | started `replicas` |
| 11 | 2025-12-06 05:56:40 | +0:10:00 | ea4a6c63 | 2.2.2 Confirm replicas are in sync | FAILED `replicas` (lag 40 s) |
| 12 | 2025-12-06 05:57:40 | +0:11:00 | ea4a6c63 | 2.2.2 Confirm replicas are in sync | retried `replicas` |
| 13 | 2025-12-06 05:58:40 | +0:12:00 | ea4a6c63 | 2.2.2 Confirm replicas are in sync | started `replicas` (attempt 2) |
| 14 | 2025-12-06 05:59:40 | +0:13:00 | ea4a6c63 | 2.2.2 Confirm replicas are in sync | PASSED `replicas` |
| 15 | 2025-12-06 06:00:40 | +0:14:00 | fd172438 | 3 GO / NO-GO for release | decided GO on `go-release` (checks green) |
| 16 | 2025-12-06 06:01:40 | +0:15:00 | ea4a6c63 | 4 Deploy to the demo hosts | noted: window 22:00-23:00 |
| 17 | 2025-12-06 06:02:40 | +0:16:00 | ea4a6c63 | 4 Deploy to the demo hosts | skipped `deploy` (rehearsal only) |

## Outcome

- 5 of 6 steps passed.
- 1 failed attempt: 2.2.2 `replicas` (lag 40 s).
- Gate `go-release`: GO by fd172438: checks green.
- Skipped 4 `deploy`: rehearsal only.

## What this record proves

The signatures prove who recorded each line and when, and that nothing was changed, removed or reordered since. They prove what people declared, not that the work itself happened.

- Checked: every signature, the hash chain, and that each event follows the rules of the runbook (order, gates, roles).
- Not proven: that two devices are two people. A device is a key; one person may hold several.
- Not proven: that this is the whole history. Without a checkpoint signed by another device, a copy that stops earlier verifies too.
- 5 declared by one person.
- 1 declared only by an AI agent.
- No outcome is backed by an attached file or a recorded command.
