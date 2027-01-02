---
title: Unraid API data limitations
created: 2026-10-19
updated: 2027-01-02
---

# Unraid API data limitations

The Python and Rust servers get their data from Unraid's GraphQL API. The API can
list a field in its schema and still never fill it in. This page names the fields
where that matters.

## Python array health

Python's `system/array` combines each array disk's status with warnings about full
disks. Its warning and critical limits are the percentage **used**. They don't
mean that a drive is failing. It looks at how full a disk is only when Unraid
reports a usable size and used space. Parity disks have no such numbers. This
summary is not a SMART test.

A disk whose own limit is null or zero uses the general limits from Unraid's
display settings. Reading those needs the API's DISPLAY permission as well as
ARRAY. If they can't be read, `summary.capacity_warnings` says what is missing.
A disk without a usable limit keeps the status that its device reports. In that
case `overall_health=HEALTHY` does not tell you that it has enough space.

The separate `health/check` subaction looks at whether the array is started or
stopped. It does not check how full the disks are.

## Per-disk I/O counters

In Unraid API **4.37.3**, the
[slot parser](https://github.com/unraid/api/blob/v4.37.3/api/src/store/state-parsers/slots.ts#L86-L88)
sets `numReads` and `numWrites` to zero and never reads the real counters. The
same parser does read `numErrors` from the slot data. So this problem does not
make a zero error count doubtful.

On these API versions, zero reads and writes do **not** prove that a disk is
idle. The fields count requests since the counters were cleared, not bytes per
second. Do not work out a disk's speed from them. Unraid's web page can use
another source, so the live activity it shows can differ from the API's answers.

Here is what each server shows:

| Where you look | What you get |
| --- | --- |
| Rust MCP `array` and CLI `array --json` | Data disks keep Unraid's `numReads`, `numWrites`, and `numErrors`, zeros included. Parity and cache disks have only `numErrors`. |
| Rust human-readable `array` | No read, write, or error columns. |
| Python `system/array` | Asks for the counters, but returns a summary without them. |
| Python `disk/disks` and `disk/disk_details` | Don't ask for these counters. |

A zero alone can't tell you that a server has this problem. An idle disk, or one
whose counters were just cleared, really has zero. Apps must not replace every
zero with "unavailable", or treat `numErrors=0` as a sign of this problem.

### Where this is tracked at Unraid

On October 19, 2026, the
[proposed fix in Unraid's API](https://github.com/unraid/api/pull/2087) was closed
without merging, and the
[issue about it](https://github.com/unraid/api/issues/2086) was still open. Do not
assume that a newer API has the fix. Check the source of its release, or watch
the counters while you read and write on purpose.

Our own report is [issue #396](https://github.com/dinglebear-ai/unraid/issues/396).
This page describes the problem. It does not fix Unraid's parser, and it does not
give the servers direct access to the machine.
