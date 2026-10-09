import sys,math
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN5804'/'VALIDATION_ENGINE'))
from calibration import *
def test_01_brier_perfect(): assert brier_score([0,1],[0,1])==0
def test_02_brier_half(): assert brier_score([.5,.5],[0,1])==.25
def test_03_log_good(): assert log_loss([.9,.1],[1,0])<.2
def test_04_log_bad(): assert log_loss([.1,.9],[1,0])>2
def test_05_clip(): assert math.isfinite(log_loss([0,1],[1,0]))
def test_06_len():
 try:brier_score([.5],[0,1])
 except ValueError:pass
 else:assert False
def test_07_range():
 try:brier_score([1.2],[1])
 except ValueError:pass
 else:assert False
def test_08_bins_count(): assert len(reliability_bins([.1,.9],[0,1],2))==2
def test_09_bin_counts(): assert sum(x['count'] for x in reliability_bins([.1,.9],[0,1],2))==2
def test_10_rate(): assert reliability_bins([.9],[1],2)[1]['event_rate']==1
def test_11_meanp(): assert reliability_bins([.9],[1],2)[1]['mean_prob']==.9
def test_12_emptybin(): assert reliability_bins([.1],[0],2)[1]['mean_prob'] is None
def test_13_bins_invalid():
 try:reliability_bins([.1],[0],0)
 except ValueError:pass
 else:assert False
def test_14_bool_outcome(): assert brier_score([1],[True])==0
