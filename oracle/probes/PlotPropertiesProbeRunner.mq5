// Original MT5 oracle runner: load PlotPropertiesProbe via iCustom and wait for its output.
void OnStart()
{
   int handle = iCustom(_Symbol, _Period, "PlotPropertiesProbe");
   Print("PLOT_PROPS_RUNNER handle=", handle, " err=", GetLastError());
   for(int i = 0; i < 100; i++)
   {
      if(FileIsExist("plot_properties_probe.txt")) break;
      Sleep(100);
   }
}
