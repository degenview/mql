// Original MT5 oracle script: IndicatorSet* calls outside an indicator program.
int g_file = INVALID_HANDLE;

void W(const string key, const string value)
{
   if(g_file != INVALID_HANDLE)
      FileWriteString(g_file, key + "=" + value + "\r\n");
}

void OnStart()
{
   g_file = FileOpen("indicator_set_script_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;

   ResetLastError();
   bool r_i = IndicatorSetInteger(INDICATOR_DIGITS, 3);
   W("script.i.digits", "s=" + IntegerToString(r_i ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   bool r_l = IndicatorSetInteger(INDICATOR_LEVELS, 2);
   W("script.i.levels", "s=" + IntegerToString(r_l ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   bool r_m = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0, 0x112233);
   W("script.i.levelcolor", "s=" + IntegerToString(r_m ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   bool r_d = IndicatorSetDouble(INDICATOR_MINIMUM, 0.0);
   W("script.d.minimum", "s=" + IntegerToString(r_d ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   bool r_dv = IndicatorSetDouble(INDICATOR_LEVELVALUE, 0, 12.5);
   W("script.d.levelvalue", "s=" + IntegerToString(r_dv ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   bool r_s = IndicatorSetString(INDICATOR_SHORTNAME, "ScriptShort");
   W("script.s.shortname", "s=" + IntegerToString(r_s ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   W("done", "1");
   FileClose(g_file);
}
