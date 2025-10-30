package com.alucard.efs_file_manager.dto;

import com.alucard.efs_file_manager.types.FileType;

import java.io.File;
import java.io.IOException;

public record FileDTO(FileType fileType, String path) {
    public FileDTO(File file) {
        boolean isDirectory =  file.isDirectory();


        this(
            isDirectory ? FileType.DIRECTORY : FileType.FILE,
            (isDirectory ? "/" : "") + file.getName()
        );
    }
}
