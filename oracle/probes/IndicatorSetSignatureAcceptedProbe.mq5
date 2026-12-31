// Original MT5 oracle script: accepted IndicatorSet*/IndicatorParameters call forms.
void OnStart()
{
   bool a1 = IndicatorSetInteger(INDICATOR_DIGITS, 0, 3);
   bool a2 = IndicatorSetInteger((int)INDICATOR_LEVELCOLOR, (int)0, (int)0x112233);
   bool a3 = IndicatorSetDouble(INDICATOR_MINIMUM, 0, 12.5);
   bool a4 = IndicatorSetDouble(INDICATOR_LEVELVALUE, 0, 1.5);
   bool a5 = IndicatorSetString(INDICATOR_SHORTNAME, "x");
   int h = 0;
   ENUM_INDICATOR t;
   MqlParam p[];
   int n = IndicatorParameters(h, t, p);
   Print(a1, a2, a3, a4, a5, n);
}
