# Performance of 0.1.0

Date: 2026-11-23. Requirement: RNF-004, a 95th percentile of API latency under 200 ms with 1,000 concurrent people.

Result: **met**, with a 95th percentile of 10.4 ms and no failed request.

## How it is measured

`tools/load/campus.js` (k6) signs in once and runs 1,000 virtual people who browse as the web client does: the home (the account, the profile, the menu, the layout and the latest notifications), the catalogue (the categories and a page of courses) and a course (the course, its sections, the progress and the grades of the person, and the next 30 days of its calendar), with a pause of one to three seconds between pages. The load ramps up to 200 people in 30 seconds and to 1,000 in a minute, holds for two minutes and ramps down. It fails when the 95th percentile of any page goes over 200 ms, or when more than 1% of the requests fail.

```sh
docker run --rm --network kampus_default \
  -e KAMPUS_LOAD_URL=http://server:8080 -e KAMPUS_LOAD_USER=admin -e KAMPUS_LOAD_PASSWORD=<password> \
  -v "$PWD/tools/load:/load" grafana/k6:1.3.0 run /load/campus.js
```

`KAMPUS_LOAD_PEOPLE` and `KAMPUS_LOAD_HOLD` change the number of people and how long the full load lasts.

## Reference hardware

One machine runs everything in Docker: Kampus in one process (`all`, release build, pool of 10 connections), PostgreSQL 17, Valkey 8.1 and k6 itself; an Intel Core i9-14900KF (32 threads) with 31 GB of memory available to Docker. The campus holds 33 courses.

## Results

| Measure | Value |
| --- | --- |
| Requests | 341,476 (1,444 per second), none failed |
| Latency | median 2.2 ms, 95th percentile 10.4 ms, 99th percentile 19.5 ms, maximum 437 ms |
| Home | 95th percentile 4.1 ms |
| Catalogue | 95th percentile 3.8 ms |
| Course | 95th percentile 13.5 ms |

The first runs found that a request could hold a database connection while it waited for another, which starved the pool under load: 0.04% of the requests failed after 30 seconds, with a maximum latency of 31 s. The fix and the guards against it are in the [security review](./security-review.md) (S-02); the results above are after it.

## Limits of this measure

The virtual people share one session, so the cost of opening sessions and of permission checks for many different people is not measured; reads dominate, as on a real campus, and changes such as grading are not part of the mix. It runs on one machine, with the load generator beside the server. The test is repeated before each release on the same hardware, and the results recorded here.

## Reports with 20,000 people

Date: 2026-12-25. Requirement: a page of a report in under 200 ms.

One course with 20,000 people enrolled and its activities, 5,760,028 visits over a year (2.2 GB with its indexes), 10,000 pieces of work handed in and 6,666 people who completed the course; a campus with the same accounts. Release build, one request after another as an administrator, the median of five after one that warms up, pages of 50 rows. Two builds of the server were running on the same machine, so the numbers are higher than on a quiet one.

| Report | First page | Page 20 |
| --- | --- | --- |
| Visits of the course; of one activity; of one person; of three days in the past | 65 to 72 ms | 65 to 70 ms |
| Who has not come in for 7 days (14,470 people) | 82 ms | 88 ms |
| Participation in an assignment (20,000 people) | 204 ms | 196 ms |
| Participation in an assignment, those who are missing (10,000) | 195 ms | 150 ms |
| Participation in a page | 162 ms | 221 ms |
| Completion of the course (20,000 people) | 187 ms | 230 ms |
| The reports of the campus | 13 to 24 ms | 14 ms |

Participation and completion stand at the limit: they say how many people they have, which counts everybody expected in the activity or enrolled in the course each time. The page itself is read by its key.

What the query plans led to:

- The visits of an activity were found by the activity and then sorted by person. The unique key is now activity, person, day and course, so the last visits of the 50 people of a page are 50 short reads of the key: from about 400 ms to 162 ms.
- Three days in the past read the visits from the newest backwards until those days, because the cursor and the period were two conditions of which the index used one. The upper end of both is now one bound, and days in the past take what the newest take.
- Who opened an activity is looked for in the whole course only when the report is narrowed to those who did or did not, and by the key alone.

## What the widgets of a page ask

Date: 2026-12-27. The same course and the same machine, with other builds running; the median of twenty after one that warms up. In 13 courses there are 780 activities that ask for something, and 1.15 million states of them.

| Widget | Asks | Median | 95th percentile |
| --- | --- | --- | --- |
| People online | 930 people in the course within five minutes, of 20,000 | 28 ms | 33 ms |
| People online | 19,200 at once, such as an examination of everybody | 158 to 187 ms | 290 to 530 ms |
| Left to do | One course with 60 activities | 27 to 46 ms | 30 to 114 ms |
| Left to do | 13 courses with 780 activities, all of them left | 114 to 130 ms | 127 to 214 ms |

Only whoever may read the people of a course asks who is online, so the second row is what one teacher waits for, not what 20,000 people ask at once. What is left to do costs as much as the activities of the courses in progress of one person, and not as the people of those courses: the state of each activity is one read of its key.

## Who may do something, of 20,000 people

Date: 2026-12-27. The list of an assignment, the reports and the progress of a course ask who of its people may hand in, or take part, which is one query of the permissions for all of them. It answers with the roles of each person, so nearly the same answer 20,000 times over. Now the people with the same roles that say something of the permission are put together first, and each set of roles is decided once.

The same course of 20,000 people, the query by itself, twelve times one after another on a machine that was also building:

| | Fastest | Median |
| --- | --- | --- |
| Person by person | 106 ms | 147 ms |
| Once for each set of roles | 56 ms | 72 ms |
