// Original MT5 oracle runner: load PlotPropertiesProbe2 and wait for its output.
void OnStart()
{
   int handle = iCustom(_Symbol, _Period, "PlotPropertiesProbe2");
   Print("PLOT_PROPS2_RUNNER handle=", handle, " err=", GetLastError());
   for(int i = 0; i < 100; i++)
   {
      if(FileIsExist("plot_properties_probe2.txt")) break;
      Sleep(100);
   }
}
