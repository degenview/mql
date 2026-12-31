// Original MT5 oracle runner: load IndicatorLevelsProbe and wait for its output.
void OnStart()
{
   int handle = iCustom(_Symbol, _Period, "IndicatorLevelsProbe");
   Print("INDICATOR_LEVELS_RUNNER handle=", handle, " err=", GetLastError());
   for(int i = 0; i < 100; i++)
   {
      if(FileIsExist("indicator_levels_probe.txt")) break;
      Sleep(100);
   }
}
