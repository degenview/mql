// Original DegenView oracle indicator: three EMAs over price for paired MT5/DegenView screenshots.
#property indicator_chart_window
#property indicator_buffers 3
#property indicator_plots 3
#property indicator_type1 DRAW_LINE
#property indicator_color1 clrAqua
#property indicator_width1 2
#property indicator_label1 "Fast EMA"
#property indicator_type2 DRAW_LINE
#property indicator_color2 clrOrange
#property indicator_width2 2
#property indicator_label2 "Slow EMA"
#property indicator_type3 DRAW_LINE
#property indicator_color3 clrYellow
#property indicator_width3 1
#property indicator_label3 "Trend EMA"

input int FastPeriod = 12;
input int SlowPeriod = 26;
input int TrendPeriod = 50;

double Fast[];
double Slow[];
double Trend[];

int OnInit()
{
    SetIndexBuffer(0, Fast, INDICATOR_DATA);
    SetIndexBuffer(1, Slow, INDICATOR_DATA);
    SetIndexBuffer(2, Trend, INDICATOR_DATA);
    PlotIndexSetInteger(0, PLOT_DRAW_BEGIN, FastPeriod - 1);
    PlotIndexSetInteger(1, PLOT_DRAW_BEGIN, SlowPeriod - 1);
    PlotIndexSetInteger(2, PLOT_DRAW_BEGIN, TrendPeriod - 1);
    PlotIndexSetInteger(0, PLOT_LINE_COLOR, clrAqua);
    PlotIndexSetInteger(1, PLOT_LINE_COLOR, clrOrange);
    PlotIndexSetInteger(2, PLOT_LINE_COLOR, clrYellow);
    IndicatorSetInteger(INDICATOR_DIGITS, _Digits);
    IndicatorSetString(INDICATOR_SHORTNAME, "Paired EMA(12,26,50)");
    return INIT_SUCCEEDED;
}

int OnCalculate(const int rates_total, const int prev_calculated,
                const datetime &time[], const double &open[],
                const double &high[], const double &low[],
                const double &close[], const long &tick_volume[],
                const long &volume[], const int &spread[])
{
    if(rates_total <= 0)
        return 0;
    int start = prev_calculated > 1 ? prev_calculated - 1 : 0;
    double a = 2.0 / (FastPeriod + 1.0);
    double b = 2.0 / (SlowPeriod + 1.0);
    double c = 2.0 / (TrendPeriod + 1.0);
    for(int i = start; i < rates_total; i++)
    {
        if(i == 0)
        {
            Fast[i] = close[i];
            Slow[i] = close[i];
            Trend[i] = close[i];
        }
        else
        {
            Fast[i] = close[i] * a + Fast[i - 1] * (1.0 - a);
            Slow[i] = close[i] * b + Slow[i - 1] * (1.0 - b);
            Trend[i] = close[i] * c + Trend[i - 1] * (1.0 - c);
        }
    }
    return rates_total;
}
