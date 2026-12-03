/** Saves `content` as a file through a temporary link; the object URL is released after the click has been handled. */
export function downloadFile(name: string, content: BlobPart, type?: string): void {
  const url = URL.createObjectURL(new Blob([content], { type }));
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
