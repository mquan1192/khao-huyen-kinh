import yaml,pathlib
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'C17_CAPABILITY_CLOSURE_V1.yaml').read_text(encoding='utf-8'))
def ready_for_c18(checkpoint_verified=False):
 return {'status':'READY_C18' if checkpoint_verified else 'BLOCKED_GUARDIAN_CHECKPOINT','next_pointer':D['next_pointer']}
