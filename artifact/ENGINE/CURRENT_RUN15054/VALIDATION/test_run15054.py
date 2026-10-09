from pathlib import Path
import importlib.util,pytest,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'HISTORICAL/uncertainty_interval_c28.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_r2200_interval(): assert m.Interval(1849,1850).contains(1850)
def test_not_point(): assert not m.Interval(1849,1850).is_point()
def test_force_point_rejected():
 with pytest.raises(ValueError):m.force_point(m.Interval(1849,1850))
def test_intersection(): assert m.Interval(1849,1851).intersect(m.Interval(1850,1852))==m.Interval(1850,1851)
def test_registry_not_point(): assert yaml.safe_load((R/'REGISTRIES/C28_BOUNDARY_UNCERTAINTY_V1.yaml').read_text())['examples']['R2200_print_window']['state']=='HISTORICAL_INTERVAL_NOT_POINT'
