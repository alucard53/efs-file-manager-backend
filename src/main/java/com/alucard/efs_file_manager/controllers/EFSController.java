package com.alucard.efs_file_manager.controllers;

import com.alucard.efs_file_manager.dto.FileDTO;
import com.alucard.efs_file_manager.types.FileType;
import org.hibernate.query.QueryParameter;
import org.springframework.web.bind.annotation.*;

import java.io.File;
import java.util.Arrays;
import java.util.List;

@RestController
public class EFSController {

    @CrossOrigin(origins = "*")
    @GetMapping("/paths/{*cwd}")
    public List<FileDTO> getPaths(@PathVariable() String cwd) {
        System.out.println("cwd: " + cwd);
        var files = new File(cwd).listFiles();
        System.out.println("files: " + Arrays.toString(files));
        if (files == null) {
            return List.of();
        }
        var directory = Arrays.stream(files).map(file -> new FileDTO(file)).sorted((a, b) -> {
            System.out.println(a + " - " + b);
            if (a.fileType() == b.fileType()) {
                return a.path().compareTo(b.path());
            }
            if (a.fileType() == FileType.DIRECTORY) {
                return -1;
            }
            return 11;
        }).toList();

        if (directory == null) {
            return List.of();
        }

        return directory;
    }
}