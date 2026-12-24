// Original DegenView QA indicator: separate-window colored histogram, signal line and levels.
#property indicator_separate_window
#property indicator_buffers 3
#property indicator_plots 2
#property indicator_minimum -100
#property indicator_maximum 100
#property indicator_level1 50
#property indicator_level2 0
#property indicator_level3 -50
#property indicator_levelcolor clrSlateGray
#property indicator_levelstyle STYLE_DOT
#property indicator_levelwidth 1
#property indicator_label1 "Pulse"
#property indicator_type1 DRAW_COLOR_HISTOGRAM
#property indicator_color1 clrDodgerBlue,clrSteelBlue,clrGoldenrod,clrTomato
#property indicator_width1 2
#property indicator_label2 "Signal"
#property indicator_type2 DRAW_LINE
#property indicator_color2 clrWhite
#property indicator_width2 2

input int Lookback = 14;
input int Smooth = 5;

double PulseBuf[];
double PulseColor[];
double SignalBuf[];

int OnInit()
{
    SetIndexBuffer(0, PulseBuf, INDICATOR_DATA);
    SetIndexBuffer(1, PulseColor, INDICATOR_COLOR_INDEX);
    SetIndexBuffer(2, SignalBuf, INDICATOR_DATA);
    PlotIndexSetDouble(0, PLOT_EMPTY_VALUE, EMPTY_VALUE);
    PlotIndexSetDouble(1, PLOT_EMPTY_VALUE, EMPTY_VALUE);
    IndicatorSetInteger(INDICATOR_DIGITS, 1);
    IndicatorSetString(INDICATOR_SHORTNAME, "VisualOscillator");
    return INIT_SUCCEEDED;
}

double ClampPulse(double v)
{
    if(v > 100.0)
        return 100.0;
    if(v < -100.0)
        return -100.0;
    return v;
}

int OnCalculate(const int rates_total,
                const int prev_calculated,
                const datetime &time[],
                const double &open[],
                const double &high[],
                const double &low[],
                const double &close[],
                const long &tick_volume[],
                const long &volume[],
                const int &spread[])
{
    if(rates_total <= 0)
        return 0;
    for(int i = 0; i < rates_total; i++)
    {
        PulseBuf[i] = 0.0;
        PulseColor[i] = 2.0;
        SignalBuf[i] = EMPTY_VALUE;
        if(i < Lookback)
            continue;
        double gain = 0.0;
        double loss = 0.0;
        for(int k = i - Lookback + 1; k <= i; k++)
        {
            double delta = close[k] - close[k - 1];
            if(delta > 0.0)
                gain += delta;
            else
                loss -= delta;
        }
        double pulse = 0.0;
        if(gain + loss > 0.0)
            pulse = (gain - loss) / (gain + loss) * 100.0;
        pulse = ClampPulse(pulse);
        PulseBuf[i] = pulse;
        int color_index = 2;
        if(pulse >= 35.0)
            color_index = 0;
        else if(pulse >= 0.0)
            color_index = 1;
        else if(pulse <= -35.0)
            color_index = 3;
        PulseColor[i] = color_index;
    }
    for(int i = Smooth - 1; i < rates_total; i++)
    {
        double sum = 0.0;
        for(int k = i - Smooth + 1; k <= i; k++)
            sum += PulseBuf[k];
        SignalBuf[i] = sum / Smooth;
    }
    return rates_total;
}
