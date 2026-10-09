
def fix(i): return i%12
def docs_fenggao(time_index): return fix(2-time_index)  # 寅 index=2, reverse
def code_fenggao(time_index): return fix(2+time_index)  # current main getTimelyStarIndex
def divergence_hours(): return [i for i in range(12) if docs_fenggao(i)!=code_fenggao(i)]
def drift_state(): return 'DOC_CODE_DRIFT_CONFIRMED_V2_6_1_DOCS_VS_MAIN_CODE'
