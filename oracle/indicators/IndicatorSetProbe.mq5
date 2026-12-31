// Original MT5 oracle indicator: IndicatorSetInteger/Double/String return values and errors.
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Buf[];
int g_file = INVALID_HANDLE;

void W(const string key, const string value)
{
   if(g_file != INVALID_HANDLE)
      FileWriteString(g_file, key + "=" + value + "\r\n");
}

void RunInit()
{
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_DIGITS, 3);
   W("init.i.digits", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_DIGITS, -1);
   W("init.i.digits_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_HEIGHT, 120);
   W("init.i.height", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_HEIGHT, -10);
   W("init.i.height_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, 2);
   W("init.i.levels2", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, -1);
   W("init.i.levels_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0x112233);
   W("init.i.levelcolor_flat", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0, 0x112233);
   W("init.i.levelcolor", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 1, 0x445566);
   W("init.i.levelcolor1", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, -1, 1);
   W("init.i.levelcolor_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 50, 1);
   W("init.i.levelcolor_high", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELSTYLE, 0, 2);
   W("init.i.levelstyle", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELSTYLE, 0, 99);
   W("init.i.levelstyle_bad", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELWIDTH, 0, 2);
   W("init.i.levelwidth", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELWIDTH, 0, -1);
   W("init.i.levelwidth_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_MINIMUM, 0.0);
   W("init.d.minimum", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_MAXIMUM, 100.0);
   W("init.d.maximum", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 1.5);
   W("init.d.levelvalue_flat", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 0, 12.5);
   W("init.d.levelvalue0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 1, 25.0);
   W("init.d.levelvalue1", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, -1, 2.5);
   W("init.d.levelvalue_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 50, 2.5);
   W("init.d.levelvalue_high", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetString(INDICATOR_SHORTNAME, "ProbeShort");
   W("init.s.shortname", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetString(INDICATOR_SHORTNAME, "");
   W("init.s.empty", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
}

void RunCalculate()
{
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_DIGITS, 4);
   W("calc.i.digits", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_HEIGHT, 80);
   W("calc.i.height", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, 0);
   W("calc.i.levels0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, 3);
   W("calc.i.levels3", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 2, 0x010203);
   W("calc.i.levelcolor", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELSTYLE, 2, 3);
   W("calc.i.levelstyle", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELWIDTH, 2, 4);
   W("calc.i.levelwidth", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_MINIMUM, -5.0);
   W("calc.d.minimum", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_MAXIMUM, 50.0);
   W("calc.d.maximum", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 2, 30.5);
   W("calc.d.levelvalue", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetString(INDICATOR_SHORTNAME, "CalcShort");
   W("calc.s.shortname", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetString(INDICATOR_SHORTNAME, 99, "ModCalc");
   W("calc.s.shortname3", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_DIGITS, 99, 5);
   W("calc.i.digits3", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_MINIMUM, 99, -7.5);
   W("calc.d.minimum3", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
}

int OnInit()
{
   SetIndexBuffer(0, Buf, INDICATOR_DATA);
   g_file = FileOpen("indicator_set_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   RunInit();
   return INIT_SUCCEEDED;
}

int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[],
                const double &open[], const double &high[], const double &low[],
                const double &close[], const long &tick_volume[], const long &volume[],
                const int &spread[])
{
   if(g_file != INVALID_HANDLE && rates_total > 0)
   {
      RunCalculate();
      W("done", "1");
      FileClose(g_file);
      g_file = INVALID_HANDLE;
   }
   return rates_total;
}
