import {createElement, Mic, Wifi,WifiOff,EthernetPort,Battery, Bluetooth,Plane,SunDim,Monitor,Cpu,MemoryStick,HardDrive,Clock,Lock, Zap,PanelLeft,Ellipsis, Bell, ChevronUp, SlidersHorizontal, Settings2, Pin, PinOff, Minus, X, MousePointer2, MousePointerBan,
  PanelsTopLeft, Keyboard, Layers, Scan, Type, Droplets, Wind, Eye, Gauge, Thermometer, Sunrise, Sunset, Umbrella, ArrowLeft,
  Power, RefreshCw, CircleAlert, Search, ChevronLeft, ChevronRight, ArrowUp, ArrowDown, Cloud, Sun, Moon, CloudRain, CloudLightning, CloudOff, CalendarDays, CornerDownLeft, LayoutGrid, CloudSun, AppWindow, Music2, Play, Pause, SkipBack, SkipForward, Maximize2, PanelTop, Volume2, VolumeX, AudioLines, ListMusic, Headphones } from 'lucide';

const icons = {Mic, Wifi,WifiOff,EthernetPort,Battery, Bluetooth,Plane,SunDim,Monitor,Cpu,MemoryStick,HardDrive,Clock,Lock, Zap,PanelLeft,Ellipsis, Bell, ChevronUp, SlidersHorizontal, Settings2, Pin, PinOff, Minus, X, MousePointer2, MousePointerBan, PanelsTopLeft,
  Keyboard, Layers, Scan, Type, Droplets, Wind, Eye, Gauge, Thermometer, Sunrise, Sunset, Umbrella, ArrowLeft, Power, RefreshCw, CircleAlert, Search, ChevronLeft, ChevronRight, ArrowUp, ArrowDown, Cloud, Sun, Moon, CloudRain, CloudLightning, CloudOff, CalendarDays, CornerDownLeft, LayoutGrid, CloudSun, AppWindow, Music2, Play, Pause, SkipBack, SkipForward, Maximize2, PanelTop, Volume2, VolumeX, AudioLines, ListMusic, Headphones};
export function icon(key: keyof typeof icons) {
  const el = createElement(icons[key]);
  el.setAttribute('aria-hidden','true');
  return el.outerHTML;
}
export const mark = `<svg class="mark" viewBox="0 0 36 36" aria-hidden="true">
  <path fill="#66e2c0" d="M3 29V9q0-4 4-4h3l6 8v7l-6-8v17z"/>
  <path fill="#99b9ff" d="M33 7v20q0 4-4 4h-3l-6-8v-7l6 8V7z"/>
  <path fill="#b3fce4" d="M10 5h7l9 12v7z"/>
  <path fill="#86d0ed" d="M26 31h-7l-9-12v-7z"/>
</svg>`;
export const wordmark = '<div class="brand" data-drag>'+mark+'Nexoryn</div>';
