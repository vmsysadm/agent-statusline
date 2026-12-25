# TODO: Dual Active/Total Indicators for Subagents and Background Tasks

## 1. Overview
Enhance `agy-statusline-win` to calculate and display both **active** and **total** counts for subagents (`SUB`) and background tasks (`TASK`) (for example: `SUB: 1/20`, `TASK: 1/3`).

---

## 2. Display Rules

| Scenario | Format | Example |
|---|---|---|
| Dual count available (total > 0) | `<active>/<total>` | `SUB: 1/5`, `TASK: 1/3` |
| Total count is 0 | `0` | `SUB: 0`, `TASK: 0` |
| Single scalar count provided | `<count>` | `SUB: 2`, `TASK: 1` |

---

## 3. Data Extraction Architecture

```
Incoming JSON Payload
   ├── subagents
   │     ├── Array of Objects -> Total = array.len(), Active = count(state in ["running", "working", "waiting_for_input"])
   │     ├── Summary Object   -> Extract .active / .running & .total
   │     └── Scalar Number    -> Display count directly
   └── tasks / background_tasks / task_count
         ├── Array of Objects -> Total = array.len(), Active = count(status in ["running", "working", "active"])
         ├── Summary Object   -> Extract .active & .total
         └── Scalar Number    -> Display count directly
```

---

## 4. Implementation Steps

### Step 1: Update Data Ingestion ([`src/data.rs`](file:///C:/Users/user/code/agy-statusline-win/src/data.rs))
- Add fields to `InputData`:
  - `tasks`: `Option<serde_json::Value>` (with aliases `background_tasks`, `bg_tasks`).
  - `active_subagents`: `Option<u64>`.
  - `active_tasks`: `Option<u64>`.
- Add helper function `parse_count_pair(val: &Option<serde_json::Value>, fallback_count: Option<u64>) -> (u64, u64, bool)`:
  - Returns `(active_count, total_count, is_dual)`.

### Step 2: Update Segment Formatting ([`src/segments.rs`](file:///C:/Users/user/code/agy-statusline-win/src/segments.rs))
- In `Segments::new`:
  - Call `parse_count_pair` for subagents and tasks.
  - Format `sub_wide`, `sub_med`, and `sub_narrow` with `active/total` when `is_dual` is true.
  - Format `bg_wide`, `bg_med`, and `bg_narrow` with `active/total` when `is_dual` is true.

### Step 3: Add Unit Tests ([`src/segments.rs`](file:///C:/Users/user/code/agy-statusline-win/src/segments.rs))
- Test array inputs with mixed lifecycle states (`running`, `idle`, `waiting_for_input`, `done`).
- Test object summaries with `active` and `total` properties.
- Test legacy scalar number inputs.
- Validate formatting across `wide`, `med`, and `narrow` widths.

### Step 4: Verification Commands
```powershell
# Run unit tests
cargo test

# Build release binary
cargo build --release

# Test with mock payload
$mock = '{"cwd":"C:\\Users\\user\\code","subagents":[{"state":"running"},{"state":"idle"},{"state":"running"}],"tasks":[{"status":"running"},{"status":"completed"}],"model":{"id":"gemini-pro"},"terminal_width":120}'
$mock | .\target\release\agy-statusline-win.exe
```
