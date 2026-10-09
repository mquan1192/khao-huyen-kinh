import pathlib,yaml
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'LR_J_CLOSURE_RUN27554.yaml').read_text())
def test_run(): assert D['run']==27554
def test_planner_end_to_end(): assert D['capabilities']['J3_planner']=='END_TO_END_MODERN_FUTURE_DATE_PLANNER'
def test_no_full_hour_claim(): assert any('full 60-day' in x for x in D['honesty_gates'])
def test_work_not_used(): assert D['work_used'] is False
def test_next_lr_k(): assert D['next_run']==27555 and D['next_long_run']=='LR-K'
