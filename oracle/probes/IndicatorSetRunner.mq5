// Original MT5 oracle runner: load IndicatorSetProbe and wait for its output.
void OnStart()
{
   int handle = iCustom(_Symbol, _Period, "IndicatorSetProbe");
   Print("INDICATOR_SET_RUNNER handle=", handle, " err=", GetLastError());
   for(int i = 0; i < 100; i++)
   {
      if(FileIsExist("indicator_set_probe.txt")) break;
      Sleep(100);
   }
}
