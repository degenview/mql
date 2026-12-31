// Original MT5 oracle script: rejected IndicatorSet*/IndicatorParameters call forms.
void OnStart()
{
   bool a1 = IndicatorSetInteger(INDICATOR_SHORTNAME, 1);
   bool a2 = IndicatorSetInteger(INDICATOR_LEVELVALUE, 0, 5);
   bool a3 = IndicatorSetDouble(INDICATOR_DIGITS, 1.5);
   bool a4 = IndicatorSetDouble(INDICATOR_SHORTNAME, 1.5);
   bool a5 = IndicatorSetDouble(INDICATOR_LEVELS, 1.5);
   bool a6 = IndicatorSetString(INDICATOR_DIGITS, "x");
   int p = 0;
   bool a7 = IndicatorSetInteger(p, 1);
   bool a8 = IndicatorSetInteger(INDICATOR_DIGITS, 1, 2, 3);
   bool a9 = IndicatorSetString(INDICATOR_SHORTNAME, "x", 1);
   int h = 0;
   ENUM_INDICATOR t;
   MqlParam m[];
   int n1 = IndicatorParameters(h, t, m, 0);
   int arr[];
   int n2 = IndicatorParameters(h, t, arr);
   Print(a1, a2, a3, a4, a5, a6, a7, a8, a9, n1, n2);
}
