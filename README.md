# Khảo Huyền Kinh — GitHub source tree

Private source-of-truth for **Khảo Huyền Kinh V0.26.0-RC1**.

- Canonical package bytes live under `artifact/` and are preserved from the supplied A1 ZIP.
- `migration_tools/verify_source.py` validates wrapper checksum coverage, Run42854 engine checksum, and RC release gates.
- GitHub metadata / CI / Skill files live outside `artifact/` and therefore do not mutate the sealed package.
- Huyền Cơ Giới is reference/router metadata only and is not required to boot this repo.
- Default persona provider is `HOST_NATIVE`. Never fetch a private persona merely because KHK is selected.

## Skills (outside the sealed package)

| Skill | Purpose |
|---|---|
| `skills/khao-huyen-kinh` | Boot / operate KHK from this source |
| `skills/khk-tu-vi` | Tử Vi pilot: intake-first workflow, `scripts/tuvi_cli.py` (JSON in/out over the Run4304–4554 Ziwei operators, engine checksum-verified, VN lunar calendar UTC+7), Vietnamese reading order and boundaries |

```bash
echo '{"calendar_type":"solar","birth_time":"1990-05-15 14:30","gender":"nam","query_year":2026}' \
  | python skills/khk-tu-vi/scripts/tuvi_cli.py --input -
PYTHONDONTWRITEBYTECODE=1 python -m pytest -p no:cacheprovider -q skills
```
