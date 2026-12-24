---
id: UC-035
name: retryDeliveries
title: Review and retry failed event deliveries
actor: Campus administrator
package: events
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-081
includes: 
extends: 
---

# UC-035 Review and retry failed event deliveries

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/retryDeliveries/README.md) | [Design](../../../03-design/use-cases/retryDeliveries/README.md) | [Implementation](../../../04-implementation/use-cases/retryDeliveries/README.md) | [Tests](../../../04-implementation/use-cases/retryDeliveries/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Whoever administers every campus of the installation (with `events.delivery.manage` in each), or the operator on the command line |
| Package | events |
| Goal | See which listeners failed and retry them once the cause is fixed |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-081 |
| Domain entities | Delivery, Listener, Event |

## Context

Listeners receive each event at least once; after the last retry a delivery goes to the dead-letter list instead of being lost.

## Preconditions

- The actor holds `events.delivery.manage` in every campus: a delivery belongs to the installation, and what failed in one campus may hold back what waits in another.

## Postconditions

- Success: the chosen deliveries are queued again.
- Failure: nothing changes.

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the dead-letter list | Lists dead deliveries with the event, the listener and the last error (RN-139) |
| 2 | Retries one or many | Queues them again, in the object's order (RN-140) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 2 | The listener belongs to a disabled plugin | The delivery stays paused until the plugin is enabled (RN-142) | Success |
| A2 | 2 | The delivery is no longer dead | It is refused and the list shows how it is now | Failure |

## Business rules

| ID | Rule |
| --- | --- |
| RN-141 | Bounded event chains |
| RN-137 | Declared events |
| RN-138 | Outbox after commit |
| RN-139 | At least once, dead letter |
| RN-140 | Order per object |
| RN-142 | Disabled listeners paused |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
