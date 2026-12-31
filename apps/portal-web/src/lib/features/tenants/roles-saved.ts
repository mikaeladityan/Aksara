type Steps = {
  /** The other tabs of the person load again (FD10). */
  reloadOtherTabs: () => void;
  /** Reads the layout and page data: the keys decide the sidebar, and the 403 page without members:read. */
  readAgain: () => Promise<void>;
  refreshLists: () => void;
};

/** `own`: the changed member is the person of this session. */
export async function rolesSaved(
  own: boolean,
  { reloadOtherTabs, readAgain, refreshLists }: Steps,
) {
  if (own) {
    // First: the 403 page takes this page away.
    reloadOtherTabs();
    await readAgain();
  }
  refreshLists();
}
