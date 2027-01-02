/**
 * Per-module visibility preferences, as persisted in the settings document.
 *
 * The type lives with the module registry, which owns the closed module id
 * set; this file only mirrors the Rust `ProductSettings` shape. The backend
 * always returns the object fully resolved: a document (or nested object)
 * missing members reads as all enabled, which is the pre-module-visibility
 * behavior.
 */
import type { ModuleVisibility } from "./modules/registry";
import type { ModuleLayout } from "./modules/layout";

export type { ModuleVisibility, ModuleLayout };

export type ProductWindowMode = "sidebar" | "floating" | "desktop";
export type SidebarSide = "left" | "right";
export type TemperatureUnit = "celsius" | "fahrenheit";
export type FloatingPresentation = "collapsed" | "expanded";
export type BackgroundType = "glass" | "solid" | "gradient" | "image" | "wallpaper";
export type TextContrast = "auto" | "light" | "dark" | "custom";
export type ResolvedContrast = "light" | "dark";
export type ImageFit = "cover" | "contain" | "stretch";
export type ImagePosition = "center" | "top" | "bottom";
export type ReviewPeriod = "daily" | "weekly" | "monthly";
export type TaskStatus = "pending" | "completed" | "cancelled" | "carried";
/**
 * Product UI language preference.
 *
 * `system` follows the operating system locale; the others force a
 * language. Supports English, Simplified Chinese, and Traditional Chinese.
 */
export type Language = "system" | "en" | "zh-Hans" | "zh-Hant";

export interface ReviewCounts {
  planned: number;
  completed: number;
  carried: number;
  cancelled: number;
  pending: number;
}

export interface ReviewDay {
  date: string;
  counts: ReviewCounts;
}

export interface ReviewCategory {
  categoryId: string | null;
  label: string;
  counts: ReviewCounts;
}

export interface ReviewTask {
  id: string;
  title: string;
  categoryName: string | null;
  status: TaskStatus;
  scheduledDate: string;
  completedAt: number | null;
  carriedFrom: string | null;
}

export interface ReviewReport {
  period: ReviewPeriod;
  anchorDate: string;
  periodStart: string;
  periodEnd: string;
  currentTaskDay: string;
  totals: ReviewCounts;
  days: ReviewDay[];
  categories: ReviewCategory[];
  tasks: ReviewTask[];
}

export interface AppearanceSettings {
  backgroundType: BackgroundType;
  solidColor: string;
  glassTintColor: string;
  glassTintOpacity: number;
  blurPx: number;
  overlayStrength: number;
  gradientStartColor: string;
  gradientEndColor: string;
  gradientAngle: number;
  imageAssetId: string | null;
  imageFit: ImageFit;
  imagePosition: ImagePosition;
  backgroundOpacity: number;
  textContrast: TextContrast;
  /** Product text colour, used when `textContrast` is `custom`. */
  customTextColor: string;
  sampledLuminance: number | null;
}

/**
 * Appearance per window mode.
 *
 * Sidebar, Floating, and Desktop each own a complete `AppearanceSettings`, so
 * editing one mode's appearance never changes another's, and switching mode
 * selects that mode's own profile.
 */
export interface AppearanceProfiles {
  sidebar: AppearanceSettings;
  floating: AppearanceSettings;
  desktop: AppearanceSettings;
}
export type WeatherCondition =
  | "clear"
  | "mainly-clear"
  | "partly-cloudy"
  | "cloudy"
  | "fog"
  | "drizzle"
  | "rain"
  | "snow"
  | "showers"
  | "thunderstorm"
  | "unknown";
export type WeatherCacheStatus = "fresh" | "stale" | "very-stale" | "missing";

export interface ProductSettings {
  geometryUnitsVersion: number;
  mode: ProductWindowMode;
  x: number | null;
  y: number | null;
  width: number;
  height: number;
  monitorIdentity: string | null;
  floatingPresentation: FloatingPresentation;
  floatingOrbX: number | null;
  floatingOrbY: number | null;
  floatingOrbMonitorIdentity: string | null;
  desktopX: number | null;
  desktopY: number | null;
  desktopWidth: number;
  desktopHeight: number;
  sidebarSide: SidebarSide;
  sidebarWidth: number;
  alwaysOnTop: boolean;
  locked: boolean;
  dayRollover: string;
  weatherLocationLabel: string;
  weatherLatitude: number | null;
  weatherLongitude: number | null;
  weatherTimezone: string;
  weatherCountry: string;
  weatherAdmin1: string;
  temperatureUnit: TemperatureUnit;
  language: Language;
  appearance: string;
  appearanceProfiles: AppearanceProfiles;
  displayName: string;
  avatarAssetId: string | null;
  /**
   * Quick Links, in display order.
   *
   * `id` is the stable identity used by edit/delete/reorder, so the array index is
   * never the identity. Names and URLs are user data and are never localized.
   */
  quickLinks: QuickLink[];
  /** Which modules the user keeps; missing stored members arrive as enabled. */
  moduleVisibility: ModuleVisibility;
  /**
   * The persisted dashboard layout document. The backend always returns a
   * version-1 document (a document without the member arrives as the default
   * layout); the effective render order is resolved by `resolveModuleLayout`,
   * never read from here directly.
   */
  moduleLayout: ModuleLayout;
  /**
   * The GitHub account the dashboard module renders, or the empty string
   * when unconfigured. Only a username ever lives here — the feature has no
   * token, no OAuth state, no credential of any kind.
   */
  githubUsername: string;
}

export interface QuickLink {
  id: string;
  name: string;
  url: string;
}

export interface AssetPayload {
  assetId: string | null;
  available: boolean;
  dataUrl: string | null;
}

export interface ContrastResult {
  resolved: ResolvedContrast;
  representativeLuminance: number;
}

export interface LocationCandidate {
  label: string;
  latitude: number;
  longitude: number;
  timezone: string;
  country: string;
  admin1: string;
}

export interface WeatherSnapshot {
  condition: WeatherCondition;
  temperature: number;
  dailyHigh: number;
  dailyLow: number;
  precipitationProbability: number;
  fetchedAt: number;
  locationKey: string;
  timezone: string;
  temperatureUnit: TemperatureUnit;
}

export interface WeatherViewState {
  configured: boolean;
  snapshot: WeatherSnapshot | null;
  cacheStatus: WeatherCacheStatus;
  cacheAgeSeconds: number | null;
  refreshRecommended: boolean;
  refreshing: boolean;
  lastRefresh: string;
}

export type GithubCacheStatus = "fresh" | "stale" | "missing";

/**
 * One complete GitHub statistics fetch, as the Rust backend normalized it.
 * `stars` is the total across the account's owned public non-fork
 * repositories (archived included); the backend never stores a partial sum,
 * so a snapshot present here is a complete traversal.
 */
export interface GithubSnapshot {
  /** The account's canonical login as GitHub names it. */
  username: string;
  followers: number;
  stars: number;
  fetchedAt: number;
}

/**
 * One complete search-index fetch (v1.3.0-G2), as the Rust backend normalized
 * it. The two totals come from GitHub's public search index — open issues
 * authored by the account anywhere, and all pull requests it authored (open,
 * merged, or closed unmerged, each once). The index only sees public activity:
 * these numbers never represent private or inaccessible work. The backend
 * never stores an incomplete search answer, so a snapshot here is complete.
 */
export interface GithubSearchSnapshot {
  /** The validated username the queries were built from. */
  username: string;
  openIssues: number;
  pullRequests: number;
  fetchedAt: number;
}

/**
 * One complete today's-commits fetch (v1.3.0-G3), as the Rust backend
 * normalized it. The count is what GitHub's public commit-search index
 * attributes to the account as author on default branches of public
 * repositories, with an author timestamp inside the local calendar day named
 * by `localDay` — it is not GitHub contribution-calendar activity, not an
 * exhaustive unique-SHA total, and never represents private or
 * not-yet-indexed work. `localDayStart` is the exact instant (unix seconds)
 * that day's local midnight began: the backend refuses a snapshot whose day
 * or midnight no longer matches this machine, so a stored snapshot here is
 * valid for the day and timezone it names.
 */
export interface GithubCommitsSnapshot {
  /** The validated username the query was built from. */
  username: string;
  commits: number;
  /** The local calendar day the count covers, `YYYY-MM-DD`. */
  localDay: string;
  /** The unix second that day's local midnight starts. */
  localDayStart: number;
  fetchedAt: number;
}

export interface GithubViewState {
  /** Whether a username is configured; false renders the setup state. */
  configured: boolean;
  /** The configured username as typed (trimmed); empty when unconfigured. */
  username: string;
  snapshot: GithubSnapshot | null;
  cacheStatus: GithubCacheStatus;
  cacheAgeSeconds: number | null;
  refreshing: boolean;
  /**
   * The search-index plane (G2), independent of the profile plane in every
   * respect: its own cache validity, its own refresh flag, its own command.
   * Only the provider rate-limit backoff is shared.
   */
  search: GithubSearchSnapshot | null;
  searchCacheStatus: GithubCacheStatus;
  searchCacheAgeSeconds: number | null;
  searchRefreshing: boolean;
  searchLastRefresh: string;
  /**
   * The commits plane (G3), independent of both planes above in every
   * respect — and with one extra validity axis: a snapshot whose local day
   * or local midnight no longer matches this machine renders as missing,
   * never as today's count. The rate-limit backoff and the shared
   * search-request budget are shared with the search plane.
   */
  commits: GithubCommitsSnapshot | null;
  commitsCacheStatus: GithubCacheStatus;
  commitsCacheAgeSeconds: number | null;
  commitsRefreshing: boolean;
  commitsLastRefresh: string;
  /** A provider rate-limit backoff is in force until `retryAfterSeconds`. */
  rateLimited: boolean;
  retryAfterSeconds: number | null;
  lastRefresh: string;
}

/**
 * Launch-admission classification reported by the Rust backend (the source of
 * truth). The frontend never inspects receipts, paths or maintenance files.
 */
export type MaintenanceMode = "managed" | "unmanaged" | "development";

export interface MaintenanceAdmissionState {
  mode: MaintenanceMode;
}

export interface ProductViewState {
  settings: ProductSettings;
  desktopExperimental: boolean;
  databasePath: string;
  /**
   * Raw operating system locale, used to resolve the `system` language
   * preference. Empty when the platform value could not be read.
   */
  systemLocale: string;
}

export interface DesktopDiagnostics {
  hwnd: string;
  parentHwnd: string;
  parentClass: string;
  shellStrategy: string;
  style: string;
  exStyle: string;
  currentDesktopHwnd: string;
  isWindowVisible: boolean;
  attachmentValid: boolean;
  recoveryCount: number;
  recoveryReason: string;
  x: number;
  y: number;
  width: number;
  height: number;
  attach: {
    status: string;
    hwnd: string;
    parentBefore: string;
    parentTarget: string;
    parentAfter: string;
    styleBefore: string;
    styleAfter: string;
    exStyleBefore: string;
    exStyleAfter: string;
    boundsBefore: string;
    boundsAfterParent: string;
    boundsFinal: string;
    desktopTargetRect: string;
    desktopClientRect: string;
    tauriScaleFactor: string;
    windowDpi: number;
    logicalBounds: string;
    physicalRequested: string;
  };
  events: string[];
}
