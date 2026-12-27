---
id: DEC-108
status: accepted
---

# DEC-108 Each person says how much of a forum they are told of, and nobody is told of what they would not find

- Date: 2026-12-25
- Context: In a course of twenty thousand people a doubt cannot reach everybody, an announcement has to, and whoever asked something wants to know that it was answered. Too many notices end in none being read. And a notice says, by itself, that something was written.
- Decision:
  - **Three levels, one after another**: the discussions the person follows, also each one that starts, or every message. It is one question with three answers for each forum, and not a subscription to the forum and another to each discussion that contradict each other.
  - **To write is to follow.** Whoever asks or answers hears of what comes after, without pressing anything, until they say that they do not want to. In the page of a discussion one button follows it and stops it.
  - **The teacher says where people start**, with a setting of the forum. By default it goes by its kind: announcements reach everybody and nobody turns them off there; a question reaches everybody, but whoever chooses otherwise; and of discussions hears whoever follows them. Of the answers to an announcement or to a question hears only whoever follows it.
  - **Whoever chose nothing** is told of the discussions of everybody and of those of their own groups. Whoever chose, of all those they read.
  - **Who is told is worked out when it is told**, some minutes after it was written, with what holds then: who takes part in the course, what is shown, conditions, groups, answers that wait for theirs and answers to one person. Whoever wrote it may still take it back, and whoever has read it meanwhile is not told.
  - **A notice never says what was written**: it names the discussion and the course, and leads to the message. So what is deleted later stays in no inbox and in no mail.
  - **Once a day**, for whoever prefers it: one notification with what happened in all their forums. It is a choice of the person and not of each forum. The hour is that of the schedule, the same for the whole installation.
  - **By which channels** is said where the rest of the notifications are, by type: announcement, discussion, answer and summary of the day. Announcements and the summary also go by email.
- Consequences: Nothing is written for each person when somebody joins a course or a forum is made. An announcement to twenty thousand people is one job and a few statements. In a forum with access conditions each follower is asked about on their own, which takes longer and happens in the background. A summary does not take the time zone of each person into account.
- Affected artifacts: `crates/activity/plugins/forum`, `Activities::admitted` in `crates/activities`, [forum](../../00-domain-model/forum.md).
