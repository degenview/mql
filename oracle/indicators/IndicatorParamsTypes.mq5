// Original MT5 oracle target indicator: remaining primitive input types for IndicatorParameters.
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
input char InChar = -5;
input uchar InUChar = 200;
input short InShort = 300;
input ushort InUShort = 400;
input uint InUInt = 500;
input ulong InULong = 600;
input float InFloat = 1.5;
double Buf[];
int OnInit() { SetIndexBuffer(0, Buf, INDICATOR_DATA); return INIT_SUCCEEDED; }
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[],
                const double &open[], const double &high[], const double &low[],
                const double &close[], const long &tick_volume[], const long &volume[],
                const int &spread[])
{ return rates_total; }
