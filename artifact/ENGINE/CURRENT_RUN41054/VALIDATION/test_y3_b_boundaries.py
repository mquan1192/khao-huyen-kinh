from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN41054/QUALIFICATION/operational_qualification_y3.py';s=importlib.util.spec_from_file_location('y3b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def c():return M.qualify()['checks']
def test_01_release(): assert c()['release_none']
def test_02_canonical(): assert c()['no_canonical']
def test_03_empirical(): assert c()['empirical_blocked']
def test_04_calendar(): assert c()['calendar_disabled']
def test_05_empirical_cap(): assert c()['empirical_disabled']
def test_06_line(): assert c()['current_line_v026']
def test_07_pointer(): assert c()['pointer_41054']
def test_08_next(): assert c()['run41055_unopened']
def test_09_no_failed(): assert M.qualify()['failed']==[]
def test_10_release_none_out(): assert M.qualify()['release_action']=='NONE'
