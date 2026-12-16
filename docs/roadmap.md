# Roadmap

1. **Foundation** · Deliver a coherent desktop, CPU, RAM, disks, running processes, live interface rates, and Windows/Linux packaging. Verify raw counters, UI failures and resource budgets.
2. **Network visibility** · Local sockets with filtering, adapter views, opt-in history. 0.2 adds a passive radar, aliases, trust labels, configuration checks and session events. Next, scope opt-in DNS visibility with explicit encrypted DNS limitations. Keep rate and endpoint measurements separate.
3. **Protection** · Evidence-based local checks, confidence, remediation guidance and transparent score coverage. Add event deduplication and system notifications. Require user approval, a tested rollback path and a narrow privilege boundary before firewall changes.
4. **Investigation** · Device topology with inferred edges labeled, approximate offline geolocation, historical reports, local model with explicit consent and constrained input. No automatic actions.
5. **Release readiness** · Native Wayland and Windows testing, longer idle and game benchmarks, accessibility, translations, opt-in tray startup, signed updates and installer verification. Review a limited Flatpak client.
6. **Companion** · Paired Android panel, then evaluate iOS and optional multi-host sync with revocable credentials.

Each milestone needs reproducible tests, an explicit coverage report and known limitations. Targets are under 150 MB RAM and 1–2% idle CPU for the whole application. A sampler-only measurement does not qualify.
