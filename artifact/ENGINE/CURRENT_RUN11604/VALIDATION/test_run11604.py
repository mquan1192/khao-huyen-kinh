import sys,pathlib
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'QIZHENG'));import modern_ephemeris_adapter_v1 as m

def test_runtime(): assert m.runtime_info()['available'] is True
def test_no_identity(): assert m.runtime_info()['historical_qizheng_identity'] is False
def test_jd(): assert 2400000<m.julian_day_ut(2000,1,1,12)<2500000
def test_seven(): assert len(m.seven_luminary_longitudes_ut(m.julian_day_ut(2000,1,1,12))['longitudes'])==7
def test_ranges(): assert all(0<=x<360 for x in m.seven_luminary_longitudes_ut(m.julian_day_ut(2000,1,1,12))['longitudes'].values())
def test_deterministic():
 jd=m.julian_day_ut(2026,9,11);assert m.seven_luminary_longitudes_ut(jd)['longitudes']==m.seven_luminary_longitudes_ut(jd)['longitudes']
def test_profile_name(): assert 'MOSEPH' in m.seven_luminary_longitudes_ut(m.julian_day_ut(2000,1,1))['profile']
def test_output_no_identity(): assert m.seven_luminary_longitudes_ut(m.julian_day_ut(2000,1,1))['historical_qizheng_identity'] is False
def test_mapping_blocked(): assert m.traditional_mapping_gate({})['status'].startswith('BLOCKED')
def test_mapping_missing(): assert 'ziqi_profile' in m.traditional_mapping_gate({})['missing']
def test_mapping_ready(): assert m.traditional_mapping_gate({k:'NAMED' for k in ['zodiac_frame','mansion_frame','lunar_node_profile','lunar_apogee_profile','ziqi_profile','house_profile']})['status']=='TRADITIONAL_MAPPING_READY'
def test_bodies(): assert m.BODIES[0]=='SUN' and m.BODIES[-1]=='SATURN'
