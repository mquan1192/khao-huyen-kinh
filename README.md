# Khảo Huyền Kinh — GitHub source tree

Private source-of-truth for **Khảo Huyền Kinh V0.26.0-RC1**.

- Canonical package bytes live under `artifact/` and are preserved from the supplied A1 ZIP.
- `migration_tools/verify_source.py` validates wrapper checksum coverage, Run42854 engine checksum, and RC release gates.
- GitHub metadata / CI / Skill files live outside `artifact/` and therefore do not mutate the sealed package.
- Huyền Cơ Giới is reference/router metadata only and is not required to boot this repo.
- Default persona provider is `HOST_NATIVE`. Never fetch a private persona merely because KHK is selected.
