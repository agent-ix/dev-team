---
type: tutorial
---
# Read a program

You will identify the leads in an existing program and check whether it has work ready to start.

## Before you start

Read [how assignments work](how-it-works.md). Use a terminal on a [configured host](../setup.md) with access to a program and its Linear projects. Stay in the same terminal. The commands work from any directory.

## Step 1. Identify the program

```sh
ix-board program list
```

Find the program key in the output. The examples use `QSL`. Replace it with your key in each command. If the list is empty, ask the coordinator for the program name and host.

## Step 2. Read the roster

```sh
ix-board program show QSL
```

Find the coordinator and the lines beginning with `lane:`. Each lane has a lead address. The number of lanes depends on your program.

## Step 3. Read the assignment

```sh
ix-board scope show --program QSL
```

The output shows the references that define the program. In the example, a single initiative supplies the projects. Your program may list projects or individual tickets.

## Step 4. Check for new work

```sh
ix-board scope status --program QSL --json
```

Find `ready_queue`. Each entry names a ticket and its next step. The example run returned an empty list.

```json
"ready_queue": []
```

Check each project's `open_by_state` counts for existing work. The example still had two tickets in progress in one project. Your counts depend on the tracker.

## Next steps

Ask [status-report](../skills/status-report/SKILL.md) to reconcile the program with pull requests before reporting delivery totals.
