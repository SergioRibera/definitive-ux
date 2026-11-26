# Coverage: variants, states and flows

A design that shows only the resting state of each control and only the destination screens is a poster, not a design. The implementer then invents the open dropdown, the selected row, the hover, the context menu and the path that leads to it, and each invention is a decision nobody made. This file is the contract every build, prototype and design file meets. Used by the build playbooks, by P25 (prototypes in Figma or Penpot), by `map-user-flows` in plan mode, by `analyze-components` (missing states) and by `design-review`.

## The rule

1. **Every interactive component ships as a variant sheet**: every state the platform allows, every variant the product uses, the inside of anything that opens. One frame per state, side by side, same data.
2. **Every screen ships with its states**: real data, loading, empty, error, and the worst case from `break-ui`.
3. **Every transient layer gets its own frame**: context menu, popover, dropdown panel, modal, sheet, toast, inline edit, drag in progress, multi-select with bulk bar. Drawn over the screen that opens it, never floating alone.
4. **Every screen and layer has an entry path**: the frames that lead to it, starting from the entry point, with the trigger visible (the row under the pointer, the right click, the long press, the shortcut).
5. **Every action has a result frame**: success, error, undo. A delete shows the undo toast; a rename shows the row renamed.

A deliverable that breaks any of the five is incomplete. On a build, a missing frame for a state the code needs, or a layer the design mentions with no frame and no entry path, is **Blocking**.

## Component minimums

States depend on the form factor: no hover on touch, TV or watch; focus is the primary state on TV and keyboard-driven desktop. Drop what the platform file rules out, keep everything else.

| Component | States and variants to draw |
| --- | --- |
| Button | default, hover, focus, pressed, disabled, loading; primary, secondary, destructive as the product uses them; with icon and long label |
| Text input | empty with label, focus, filled, hover, disabled, read-only, error with message, help text, long value, with prefix or suffix |
| Dropdown, select, combobox | closed with placeholder, closed with value, hover, focus, open with the panel visible, item hover or keyboard highlight, item selected (mark plus label), item disabled, group header and separator, long label truncated, more than ~15 items (scroll and search), no results, loading, error, disabled control |
| Menu, context menu | the trigger, the open menu over its screen, item hover or highlight, item with shortcut, item with submenu and the submenu open, destructive item, disabled item, separator, checked item |
| List or table row | default, hover, focus, selected, multi-selected with bulk bar, pressed, dragging, disabled, with long content, the row's actions revealed (on hover on pointer platforms, always visible or behind a menu on touch) |
| Tabs, segmented control, nav item | default, hover, focus, active or current, disabled, overflow when the labels do not fit |
| Checkbox, radio, switch | off, on, mixed (checkbox), hover, focus, disabled in both values, with long label, with error |
| Dialog, sheet, popover | open over its parent with the scrim, with the primary and secondary action, with error, loading on submit, scrolling content, the closed state it returns to |
| Toast, banner | info, success, warning, error, with action, with undo, stacked |
| Card or tile | default, hover, focus, selected, with missing image, with long title, loading skeleton |
| Slider, stepper | min, max, mid, focus, dragging, disabled, with value label |
| Tooltip | the trigger and the tooltip open; keyboard focus shows it too |

Every state reads from the same tokens (`design-source`); a state drawn with a color or size that is not a token is a finding for `analyze-components`.

## Screen minimums

| State | What it shows |
| --- | --- |
| Populated | realistic data, the amount a real user has, not three tidy rows |
| Loading | skeleton or the stack's loading idiom, layout already in place |
| Empty, first use | what goes here and the first action |
| Empty, no results | the filter or query that caused it and how to clear it |
| Error | what failed, next to where, with the recovery action |
| Partial or offline | what is stale, what still works |
| Permission or locked | why, and who can change it |
| Worst case | the longest strings and largest numbers from `break-ui` |
| Each layer the screen can open | per rule 3 above |

## Flow planning

Before drawing any screen, plan the flow (`map-user-flows` plan mode): entry point, each step, each branch, each exit. Then for every screen in the plan:

- the frame before it, with the trigger visible;
- the screen itself in its states;
- each layer it opens, as a separate frame over it;
- the result of each action, including the failure branch.

Example, a list screen whose design has a context menu on each item: frames for (1) the screen populated, (2) a row under the pointer with its hover, (3) the context menu open on that row over the screen, (4) the rename inline edit opened from the menu, (5) the renamed row, (6) delete chosen, (7) the confirmation or the undo toast, (8) the list after delete, (9) the same menu reached by keyboard (focus on the row, the menu key or shortcut) and by long press on touch, plus how the user arrives at the list from the entry point. A design that shows only frame (1) with a note "items have a context menu" fails the contract.

## Prototype files (Figma, Penpot)

When the deliverable is a design file:

- **Pages**: `Flows` (one horizontal row per flow, frames in order, left to right), `Components` (variant sheets), `States` (screen states not on a flow row), `Coverage` (the table below).
- **Components**: one component per control with its states as variants. Figma: a component set with a `State` property (`Default`, `Hover`, `Focus`, `Pressed`, `Disabled`, `Open`, `Selected`, `Error`, `Loading`) and a `Variant` property where the product has more than one. Penpot: components with variants where the version supports them, otherwise one main component per state named `Dropdown / State=Open`. Screens use instances, never detached copies.
- **Frame names**: `<flow>/<step> <screen> - <state>`, for example `files/03 File list - context menu open`.
- **Prototype links**: every trigger is wired. Click or tap navigates or opens the overlay; hover swaps to the hover variant on pointer platforms; overlays open as overlays over their parent frame, not as new screens; every overlay has a close or back path wired.
- **Auto layout on every frame and component**, with each child's sizing set on purpose (hug, fixed, fill). The implementer translates that sizing with the containment rows in `stack-map`; a fill child next to fixed siblings is the most common overflow source (see the stack map's layout containment section).
- **Coverage table** on the `Coverage` page and in the delivery note:

| Element | State or step | Frame | Status |
| --- | --- | --- | --- |
| Dropdown | open, item selected | `Components / Dropdown / State=Open` | drawn |
| File list | context menu open | `files/03 File list - context menu open` | drawn |
| File list | offline | none | gap, needs a decision |

A gap is allowed only when it is named in the table with the decision it needs.

## Code builds

The same contract applies to code. A component built in code has a branch for each state in its minimum row (hover, focus, pressed, disabled, open, selected, loading, error) in the stack's idiom from `stack-map`. A screen has its loading, empty and error branches from the first commit. A layer named in the plan exists and is reachable from its trigger. When the build also renders a preview (a story, a showcase screen, a `freya-testing` snapshot), the preview shows the variant sheet, not only the default.
