// Original MT5 oracle runner: load PlotPropertiesProbe3 and wait for its output.
void OnStart()
{
   int handle = iCustom(_Symbol, _Period, "PlotPropertiesProbe3");
   Print("PLOT_PROPS3_RUNNER handle=", handle, " err=", GetLastError());
   for(int i = 0; i < 100; i++)
   {
      if(FileIsExist("plot_properties_probe3.txt")) break;
      Sleep(100);
   }
}
