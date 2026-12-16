# Roadmap

1. **Foundation** · Deliver a coherent desktop, CPU, RAM, disks, running processes, live interface rates, and Windows/Linux packaging. Verify raw counters, UI failures and resource budgets.
2. **Network visibility** · Local sockets with filtering, adapter views, opt-in history. 0.2 adds a passive radar, aliases, trust labels, configuration checks and session events. 0.3 adds user-initiated resolver reads and comparison. DNS query history is out of scope. Keep rate and endpoint measurements separate.
3. **Protection** · 0.3 adds five evidence-backed local checks per platform, explicit missing data, review guidance and grouped events. 0.4 adds opt-in local notifications, event filters, quiet hours and sustained resource thresholds. Next, expand evidence-based checks. Require user approval, a tested rollback path and a narrow privilege boundary before firewall changes.
4. **Investigation** · 0.5 adds calendar reports, observed volumes and a separately enabled 24-hour activity view. 0.6 adds offline TCP country attribution and an adapter-based topology view. Next, add a local model with explicit consent and constrained input, audit files and profile backups. No automatic actions.
5. **Release readiness** · 0.3 adds opt-in tray controls, Eco mode and less frequent hidden-window updates. 0.4 measures two native launch profiles. Next, validate native Wayland and Windows, measure idle and gaming use, check accessibility and translations, test signed updates and verify installers. Review a limited Flatpak client.
6. **Companion** · Paired Android panel, then evaluate iOS and optional multi-host sync with revocable credentials.

Each milestone needs reproducible tests, an explicit coverage report and known limitations. Targets are under 150 MB RAM and 1–2% idle CPU for the whole application. A sampler-only measurement does not qualify.
