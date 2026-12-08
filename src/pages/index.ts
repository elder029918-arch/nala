// Registra las páginas del notch. El orden visible lo deciden los ajustes (ver order.ts).
import { registerPage } from './registry';
import { PAGE_META } from './meta';
import HomePage from './home/HomePage.svelte';
import MusicPage from './music/MusicPage.svelte';
import PomodoroPage from './pomodoro/PomodoroPage.svelte';
import TodoPage from './todo/TodoPage.svelte';
import WaterPage from './water/WaterPage.svelte';
import CalendarPage from './calendar/CalendarPage.svelte';
import ShelfPage from './shelf/ShelfPage.svelte';
import ChatPage from './chat/ChatPage.svelte';
import WeatherPage from './weather/WeatherPage.svelte';
import PrayerPage from './prayer/PrayerPage.svelte';
import WidgetsPage from './widgets/WidgetsPage.svelte';
import TodayPage from './today/TodayPage.svelte';

registerPage({ id: 'home', ...PAGE_META.home, component: HomePage });
registerPage({ id: 'music', ...PAGE_META.music, component: MusicPage });
registerPage({ id: 'pomodoro', ...PAGE_META.pomodoro, component: PomodoroPage });
registerPage({ id: 'todo', ...PAGE_META.todo, component: TodoPage });
registerPage({ id: 'water', ...PAGE_META.water, component: WaterPage });
registerPage({ id: 'calendar', ...PAGE_META.calendar, component: CalendarPage });
registerPage({ id: 'shelf', ...PAGE_META.shelf, component: ShelfPage });
registerPage({ id: 'chat', ...PAGE_META.chat, component: ChatPage });
registerPage({ id: 'weather', ...PAGE_META.weather, component: WeatherPage });
registerPage({ id: 'widgets', ...PAGE_META.widgets, component: WidgetsPage });
registerPage({ id: 'prayer', ...PAGE_META.prayer, component: PrayerPage });
registerPage({ id: 'today', ...PAGE_META.today, component: TodayPage });
