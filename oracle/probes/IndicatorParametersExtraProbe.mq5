// Original MT5 oracle script: custom input overrides, extra arguments and static arrays.
int g_file = INVALID_HANDLE;

void W(const string key, const string value)
{
   if(g_file != INVALID_HANDLE)
      FileWriteString(g_file, key + "=" + value + "\r\n");
}

void Dump(const string key, const int handle, MqlParam &params[])
{
   ENUM_INDICATOR type = (ENUM_INDICATOR)12345;
   ResetLastError();
   int n = IndicatorParameters(handle, type, params);
   int e = GetLastError();
   W(key + ".head",
     "n=" + IntegerToString(n) + ",e=" + IntegerToString(e) +
     ",t=" + IntegerToString((int)type) + ",sz=" + ArraySize(params));
   for(int i = 0; i < ArraySize(params); i++)
   {
      W(key + ".p." + IntegerToString(i),
        "t=" + IntegerToString((int)params[i].type) +
        ",i=" + IntegerToString(params[i].integer_value) +
        ",d=" + DoubleToString(params[i].double_value, 8) +
        ",s=" + params[i].string_value);
   }
}

void OnStart()
{
   g_file = FileOpen("indicator_parameters_extra_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;

   int overridden = iCustom(_Symbol, _Period, "IndicatorParamsTarget",
      99, 1234567890124, -2.5, false, "world", clrBlue,
      D'2021.02.03 04:05:06', PERIOD_M15, 0);
   W("override.handle", "h=" + IntegerToString(overridden) + ",e=" + IntegerToString(GetLastError()));
   MqlParam op[];
   Dump("override", overridden, op);

   int extra = iCustom(_Symbol, _Period, "IndicatorParamsTarget",
      42, 0, 0.0, true, "s", clrGreen,
      D'2020.01.01 00:00:00', PERIOD_M1, 5, 777, "ignored");
   W("extra.handle", "h=" + IntegerToString(extra) + ",e=" + IntegerToString(GetLastError()));
   MqlParam ep[];
   Dump("extra", extra, ep);

   int one = iCustom(_Symbol, _Period, "IndicatorParamsOne");
   W("one.handle", "h=" + IntegerToString(one) + ",e=" + IntegerToString(GetLastError()));
   MqlParam d0[];
   Dump("one.dyn0", one, d0);
   MqlParam d5[];
   ArrayResize(d5, 5);
   Dump("one.dyn5", one, d5);
   MqlParam f2[2];
   Dump("one.fixed2", one, f2);
   MqlParam f3[3];
   Dump("one.fixed3", one, f3);

   W("done", "1");
   FileClose(g_file);
}
