import React, { FunctionComponent, PropsWithChildren } from 'react';
import { useDropzone } from 'react-dropzone';
import { makeStyles } from 'tss-react/mui';

const useStyles = makeStyles()((theme) => ({
  idle: {
    border: `2px solid transparent`,
  },
  fileDrag: {
    border: `2px solid ${theme.palette.primary.main}`,
  },
  fileDragError: {
    border: `2px solid ${theme.palette.error.main}`,
  },
}));

export interface UploadZoneProps {
  className?: string;
  accept?: string;
  multiple?: boolean;
  onUploadFiles: (uploadFiles: File[]) => void;
}

const UploadZone: FunctionComponent<PropsWithChildren<UploadZoneProps>> = ({ className, children, onUploadFiles, accept, multiple = false }) => {
  const { getRootProps, getInputProps, isDragActive, isDragReject } = useDropzone({ accept: accept && { [accept]: [] }, multiple, onDrop: onUploadFiles, noClick: true, noKeyboard: true, noPaste: true });
  const { cx } = useStyles();
  const rootClasses = useRootClasses(isDragActive, isDragReject);
  const rootProps = getRootProps({ className: cx(rootClasses, className) });

  return (
    <div {...rootProps}>
      <input {...getInputProps()} />
      {children}
    </div>
  );
};

export default UploadZone;

function useRootClasses(isDragActive: boolean, isDragReject: boolean) {
  const { classes } = useStyles();

  if (!isDragActive) {
    return classes.idle;
  }

  return isDragReject ? classes.fileDragError : classes.fileDrag;
}