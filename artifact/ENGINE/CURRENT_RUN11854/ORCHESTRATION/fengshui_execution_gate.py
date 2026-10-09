import yaml,pathlib
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'FENGSHUI_CAPABILITY_DEBT_C17_V1.yaml').read_text(encoding='utf-8'))
def gate(ctx):
 m=[k for k in D['requirements_for_operator'] if not ctx.get(k)]
 return {'status':'BLOCKED_PROFILE_REQUIRED' if m else 'NAMED_PROFILE_OPERATOR_INPUT_READY','missing':m,'generic_engine_allowed':False}
