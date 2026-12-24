# Hand-off context

`.specle/context.json` maintenance is **enabled**: agents record milestones at first activation, the approved-to-committed transition, and each archive event, plus useful current-focus/todo/directive entries at hand-off boundaries.

Reviewing agents (those who neither built nor participated in the feature's design) may **read** `context.json` but may **not write or update it**. Only an agent that built or participated in designing the work may update context.
