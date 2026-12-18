# AEGIS agent workflow

## Efficient development and CI

- Read the roadmap and relevant tests before making changes. Group related work into coherent commits; do not push each small edit.
- Before pushing code, install dependencies when needed (`npm ci --no-fund`), run `npm test` and `npm run build`, and run the relevant Rust tests (`cargo test --release --locked --manifest-path src-tauri/Cargo.toml --lib`) when the environment supports them. Check for case-insensitive tracked filename collisions, particularly TypeScript module names, for Windows compatibility. Report any checks that cannot run locally.
- Do not trigger a redundant manual workflow if the push already started a suitable CI run. A manual packaging run is appropriate when verified artifacts are actually required.
- Record the workflow run ID, head SHA, and last observed state. Check once initially; while queued or running, wait at least 60 seconds between status queries (prefer 120 seconds or provider-native waiting). Use the waiting time for independent work. If the tools cannot wait, stop polling and report pending status rather than rapidly calling the same endpoint.
- After 5 unchanged observations, back off further (up to 5 minutes) or hand off the pending run. Never spin in a rapid status loop. Only fetch detailed jobs or logs when a status changes or when diagnosing a terminal failure.
- If a job fails, inspect the failed step and logs, fix the root cause, and repeat relevant local checks before a new push. Retry an unchanged job only for a documented transient infrastructure issue, at most once.
- Do not weaken, skip, or hide failed checks to obtain a green build. Verify the exact candidate commit and required Windows/Linux tests before publishing a release. Clearly report pending, failed, and untested checks.
- Never cancel an intentional manual packaging run just to supersede an automatic CI run. Documentation-only changes ordinarily do not need a full desktop build.
- Report progress in milestones, not each status request. Keep the final report clear about changes, checks, release state and outstanding issues.
