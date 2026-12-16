---
name: workflow-design
description: The step after Discovery. Draw use-case signatures and aggregate structure. No implementation yet.
tags: [workflow, ddd]
stability: stable
---

# Workflow — Design

## When to use
When Discovery is done. Before Skeleton.
A stage that draws **signatures only** and never implements.

## Checklist
- [ ] List use cases per bounded context (verb names)
- [ ] Define input/output signatures for each use case
- [ ] State invariants per aggregate
- [ ] Define candidate domain events
- [ ] Name repository port candidates per Aggregate
- [ ] Name each external dependency as a port candidate (interface name and likely methods)

## Output

Save to `docs/design.md`:

```markdown
# <Domain> — Design

## Use Cases (Ordering)
- `placeOrder(customerId, lines): OrderId`
- `cancelOrder(orderId, reason): void`
- `confirmPayment(orderId, paymentId): void`

## Aggregates

### Order (root)
- Identity: `OrderId`
- State: `status`, `lines`, `customerId`
- Invariants:
  - lines cannot be empty
  - cannot cancel in SHIPPED state
  - total = sum(line amounts)
- Methods (signatures only):
  - `place(...)`, `cancel(reason)`, `confirm()`

## Domain Events
- `OrderPlaced(orderId, customerId, total)`
- `OrderCancelled(orderId, reason)`
- `OrderConfirmed(orderId)`

## Port candidates (confirmed in Implement)
- `OrderRepository.findById(id): Order?`
- `OrderRepository.save(order): void`
- `PaymentGateway.charge(orderId, amount): PaymentResult`
```

Use-case signatures are decided here; the external contract follows in
Delivery Plan. Outbound ports are only candidates: each Implement cycle adds the
methods its use case calls (`workflow/implement.md`, step 2).

## Prohibited
- **No implementation code** — do not write method bodies. Signatures only.
- **No framework dependencies** — no `@Service`, `@Entity`, etc.
- **No DTO design** — that is the Skeleton/Implement stage.
- **No infinite abstraction** — one interface level. No Adapter pattern.
- **No final port method list** — a port method is confirmed only when a use case calls it.

## Next step
After user approval -> `workflow-delivery-plan`. Small Craft paths may skip
Delivery Plan and go to `workflow-skeleton` when scope is already one use case.
