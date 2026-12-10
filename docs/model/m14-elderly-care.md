# M-14 Elderly care

Some older ones need help to stay close to the congregation: a ride to the meetings, regular visits,
or help with shopping and appointments. *Users › Elderly care* organises that help: who needs it,
what help, who gives it, and when.

Status: **built** (2026-12-10, D-85). The model below is what was built; the original proposal and
its questions follow for reference.

## Built

| Record | Fields | Notes |
|---|---|---|
| Kind of help (`care_kinds`) | id, name, built in | *Transport* (1) and *Care visit* (2) come with the app and show in the user's language until renamed. Others are added by the congregation. A kind used by a task cannot be removed. |
| Task (`care_tasks`) | kind, person helped, helpers, schedule (optional), notes, visits | One task per person and kind. The schedule repeats like other tasks; each time shows in the helpers' *My assignments*. Notes are for practical details only (the form says so: no health details). |
| Visit or ride | day, by (optional helper), note | Inside the task. Only days that took place (not in the future). The page shows the last one. |

Both collections are in the people domain; the *Users › Elderly care* write permission covers them.
Deleting a person removes their tasks and takes them out of other tasks' helpers.

## Proposal

```mermaid
erDiagram
    PERSON ||--o| CARE_PLAN : "needs care (has)"
    CARE_PLAN ||--o{ CARE_NEED : lists
    CARE_NEED }o--o{ PERSON : "helpers (Elderly care privilege)"
    CARE_NEED ||--o{ CARE_VISIT : "visits and rides (history)"
```

| Record | Fields | Notes |
|---|---|---|
| Care plan | person, contact notes, start date, active | One per person who needs care. Infirm publishers (M-01) are proposed first. |
| Care need | kind (transport to meetings, visit, shopping, medical appointments, other), how often (each meeting, weekly, every two weeks, monthly, once), helpers | Helpers are people with the **Elderly care** privilege. |
| Visit or ride | date, need, helper, done or not, note | The history; shows when the last visit was and who is due next. |

**Screens (proposal):** a list of the people who need care, with filters (kind of help, group,
"no visit in the last N weeks"); the care plan page with its needs and helpers; and a week view of
the rides to the next meetings.

## Questions

| # | Question | Proposal |
|---|---|---|
| E1 | Which kinds of help do you organise? | Transport to meetings, visits, shopping, medical appointments, other. |
| E2 | Transport: is a driver assigned for every meeting (a rota), or is it a standing arrangement (Brother X always drives Sister Y)? | Both: a standing driver, with a rota where needed. |
| E3 | Visits: is a fixed rhythm enough (for example every two weeks), with a warning when a visit is overdue? | Yes. |
| E4 | Should the helper record each visit or ride (history), or is the plan enough? | Record visits; rides only when they did not happen. |
| E5 | Who may see care plans? They can hold health information (special category data, R-020). | Only users with a care permission; notes stay short. |
| E6 | Can a person who needs care be someone outside the congregation's publishers (for example a relative)? | No, only people in M-01. |
