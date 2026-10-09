import yaml,pathlib
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'GRAND_CAPABILITY_MATRIX_RUN12254_V1.yaml').read_text(encoding='utf-8'))
def terminal_state(fresh_unzip_verified=False):
 return {'status':'HANDOFF_VERIFIED_NEW_CHAT_READY' if fresh_unzip_verified else 'HANDOFF_REQUIRED','next_pointer':D['next_pointer'],'continuation_state':D['continuation_state']}
def predictive_claim_allowed(): return False
