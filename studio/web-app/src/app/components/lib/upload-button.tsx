import React, { useRef, forwardRef } from 'react';
import IconButton, { type IconButtonProps } from '@mui/material/IconButton';

export interface UploadButtonProps extends Omit<IconButtonProps, 'onClick'> {
  accept?: string;
  multiple?: boolean;
  onUploadFiles: (uploadFiles: File[]) => void;
}

const UploadButton = forwardRef<HTMLButtonElement, UploadButtonProps>(({ children, accept, multiple, onUploadFiles, ...props }, ref) => {
  const inputRef = useRef<HTMLInputElement>(null);

  const handleUpload = (e: React.ChangeEvent<HTMLInputElement>) => {
    const files = Array.from(e.target.files ?? []);
    onUploadFiles(files);
  };

  return (
    <>
      <input ref={inputRef} type="file" accept={accept} hidden multiple={multiple} onChange={handleUpload} />

      <IconButton {...props} ref={ref} onClick={() => inputRef.current?.click()}>
        {children}
      </IconButton>
    </>
  );
});

export default UploadButton;