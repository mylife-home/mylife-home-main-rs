import { FunctionComponent, PropsWithChildren } from 'react';
import { useDropzone } from 'react-dropzone';
import Box from '@mui/material/Box';

export interface UploadZoneProps {
  className?: string;
  accept?: string;
  multiple?: boolean;
  onUploadFiles: (uploadFiles: File[]) => void;
}

const UploadZone: FunctionComponent<PropsWithChildren<UploadZoneProps>> = ({ className, children, onUploadFiles, accept, multiple = false }) => {
  const { getRootProps, getInputProps, isDragActive, isDragReject } = useDropzone({ accept: accept ? { [accept]: [] } : undefined, multiple, onDrop: onUploadFiles, noClick: true, noKeyboard: true, noPaste: true });
  const borderColor = getBorderColor(isDragActive, isDragReject);

  return (
    <Box {...getRootProps({ className })} sx={{ border: 2, borderColor }}>
      <input {...getInputProps()} />
      {children}
    </Box>
  );
};

export default UploadZone;

function getBorderColor(isDragActive: boolean, isDragReject: boolean) {
  if (!isDragActive) {
    return 'transparent';
  }

  return isDragReject ? 'error.main' : 'primary.main';
}
