# Native power manager
Displays AC and battery status, checks S1/S2/S3 capability, requests non-forced suspend only after confirmation (default No). Does not elevate privileges, configure power plans, hibernate or implement ACPI drivers. Suspend may fail if privileges or guest support are absent. Do not exercise suspend automatically in CI. Compilation and physical resume validation pending.
