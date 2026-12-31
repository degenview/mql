// Original MT5 oracle target indicator: typed inputs for IndicatorParameters.
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
enum EMode { ModeA = 0, ModeB = 5 };
input int InInt = 7;
input long InLong = 1234567890123;
input double InDouble = 1.25;
input bool InBool = true;
input string InString = "hello";
input color InColor = clrRed;
input datetime InDate = D'2020.01.02 03:04:05';
input ENUM_TIMEFRAMES InPeriod = PERIOD_H1;
input EMode InMode = ModeB;
double Buf[];
int OnInit()
{
   SetIndexBuffer(0, Buf, INDICATOR_DATA);
   return INIT_SUCCEEDED;
}
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[],
                const double &open[], const double &high[], const double &low[],
                const double &close[], const long &tick_volume[], const long &volume[],
                const int &spread[])
{
   return rates_total;
}
