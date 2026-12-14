# persistence

Database persistence for the Cribbage application.

This crate manages the application's database state independently of the event journal and snapshots, which are managed by Tellus.

## Summary

`cribbage-persistence` provides the database infrastructure for:

- **Write-side updates:** applying database changes after successfully persisted domain events.
- **Read-side projections:** maintaining query-optimised representations of the application state.
- **Database queries:** retrieving projected data for use by the application layer.
