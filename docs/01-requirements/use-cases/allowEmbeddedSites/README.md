---
id: UC-065
name: allowEmbeddedSites
title: Choose the sites links may show inside a page
actor: Campus administrator
package: materials
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-065 Choose the sites links may show inside a page

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/allowEmbeddedSites/README.md) | [Design](../../../03-design/use-cases/allowEmbeddedSites/README.md) | [Implementation](../../../04-implementation/use-cases/allowEmbeddedSites/README.md) | [Tests](../../../04-implementation/use-cases/allowEmbeddedSites/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Campus administrator (with `activity_link.sites.manage`) |
| Package | materials |
| Goal | Let courses show the sites the campus trusts, and no other |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Setting value |

## Context

A site shown inside a page looks like a part of the campus, so the campus decides which ones may be.

## Preconditions

- The administrator may change the settings of the campus.

## Postconditions

- Success: the links of the campus to those sites are shown inside their pages, when the teacher chose so
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the settings of the campus and finds the sites shown inside a page | Shows the list, empty from the start |
| 2 | Writes a site per line, or a whole domain with *. before it, and saves | Keeps the list (RN-250); each link follows it the next time it is opened |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 2 | A site is taken from the list | Its links open in a new tab from then on | Continues at 2 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-250 | Sites shown inside a page |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
